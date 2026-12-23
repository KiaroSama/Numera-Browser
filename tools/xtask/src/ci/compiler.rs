//! Scoped compiler receipt projection and bounded diagnostic cache sanitization.
//! Raw rustc tracing is never published; timing covers observed receipts only.
use super::{Result, fail};
use numera_core::ownership::file_stat::{self, Stat};
use serde_json::Value;
use std::{
    cell::RefCell,
    collections::BTreeMap,
    fs::{self, File, OpenOptions},
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    process::Command,
    rc::Rc,
    time::Instant,
};

mod projection;
pub use projection::{
    Projection, Scope, active, cache_policy, configure, environment, observe_current,
};
pub const TARGET: &str = "rustc_codegen_ssa::back::link";
pub const LINE_BYTES: usize = 65536;
#[derive(Clone, Copy)]
pub struct Limits {
    pub bytes: u64,
    pub total: u64,
    pub line: usize,
}
impl Default for Limits {
    fn default() -> Self {
        Self {
            bytes: 2 * 1024 * 1024,
            total: 32 * 1024 * 1024,
            line: LINE_BYTES,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Identity {
    pub device: u64,
    pub inode: u64,
    pub size: u64,
    pub modified: i128,
    pub changed: i128,
    pub links: u64,
}
pub fn identity(stat: &Stat, platform: &str) -> Identity {
    Identity {
        device: stat.device,
        inode: stat.inode,
        size: stat.size,
        modified: stat.modified_ns,
        changed: if platform == "win32" {
            stat.birth_ns.unwrap_or(stat.changed_ns)
        } else {
            stat.changed_ns
        },
        links: stat.links,
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CacheError {
    pub cause: &'static str,
    pub errno: u32,
    pub winerror: u32,
    pub kind: Option<io::ErrorKind>,
}
impl std::fmt::Display for CacheError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Compiler diagnostic cache could not be sanitized")
    }
}
impl std::error::Error for CacheError {}
impl CacheError {
    pub fn new(cause: &'static str) -> Self {
        Self {
            cause,
            errno: 0,
            winerror: 0,
            kind: None,
        }
    }
    pub fn codes(cause: &'static str, errno: &Value, winerror: &Value) -> Self {
        let code = |v: &Value| {
            v.as_u64()
                .filter(|v| *v <= u32::MAX as u64)
                .map_or(0, |v| v as u32)
        };
        Self {
            cause,
            errno: code(errno),
            winerror: code(winerror),
            kind: None,
        }
    }
}
impl From<io::Error> for CacheError {
    fn from(error: io::Error) -> Self {
        let code = error
            .raw_os_error()
            .and_then(|v| u32::try_from(v).ok())
            .unwrap_or(0);
        Self {
            cause: "os",
            errno: if cfg!(windows) { 0 } else { code },
            winerror: if cfg!(windows) { code } else { 0 },
            kind: Some(error.kind()),
        }
    }
}
type CacheResult<T> = std::result::Result<T, CacheError>;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Read,
    Write,
    Flush,
    Replace,
}
/// Typed hooks surround actual filesystem boundaries; the default implementation
/// always executes the real read/write/sync/replace operations.
pub trait Access {
    fn before(&mut self, _step: Step, _path: &Path) -> CacheResult<()> {
        Ok(())
    }
    fn path(&mut self, path: &Path) -> CacheResult<Stat> {
        Ok(file_stat::path(path)?)
    }
    fn file(&mut self, file: &File) -> CacheResult<Stat> {
        Ok(file_stat::file(file)?)
    }
}
pub struct Native;
impl Access for Native {}
pub type Seen = BTreeMap<PathBuf, Identity>;
fn regular<A: Access>(access: &mut A, path: &Path, directory: bool) -> CacheResult<Stat> {
    let stat = access.path(path)?;
    if stat.reparse
        || if directory {
            !stat.directory
        } else {
            !stat.regular || stat.links != 1
        }
    {
        return Err(CacheError::new("ownership"));
    }
    Ok(stat)
}
fn json(bytes: &[u8]) -> CacheResult<Value> {
    super::decode(bytes).map_err(|error| {
        let text = error.to_string();
        CacheError::new(if text.contains("Duplicate compiler field") {
            "duplicate"
        } else if text.contains("Invalid compiler number") || text.contains("number out of range") {
            "number"
        } else if text.contains("recursion limit") {
            "recursion"
        } else {
            "json"
        })
    })
}
struct Temporary(PathBuf);
impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}
fn replace<A: Access>(
    path: &Path,
    bytes: &[u8],
    before: &Stat,
    access: &mut A,
    platform: &str,
) -> CacheResult<()> {
    let parent = path.parent().ok_or_else(|| CacheError::new("ownership"))?;
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|_| CacheError::new("validation"))?
        .as_nanos();
    let temporary =
        Temporary(parent.join(format!("compiler-phase-{}-{nonce}", std::process::id())));
    let mut options = OpenOptions::new();
    options.read(true).write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(&temporary.0)?;
    access.before(Step::Write, path)?;
    file.write_all(bytes)?;
    access.before(Step::Flush, path)?;
    file.flush()?;
    file.sync_all()?;
    file.seek(SeekFrom::Start(0))?;
    let mut check = Vec::new();
    Read::by_ref(&mut file)
        .take(bytes.len() as u64 + 1)
        .read_to_end(&mut check)?;
    if check != bytes {
        return Err(CacheError::new("readback"));
    }
    drop(file);
    if identity(&regular(access, path, false)?, platform) != identity(before, platform) {
        return Err(CacheError::new("identity"));
    }
    access.before(Step::Replace, path)?;
    fs::rename(&temporary.0, path)?;
    Ok(())
}
pub fn sanitize(root: &Path, seen: &mut Seen) -> CacheResult<u64> {
    sanitize_with(
        root,
        seen,
        &mut Native,
        Limits::default(),
        if cfg!(windows) {
            "win32"
        } else {
            std::env::consts::OS
        },
    )
}

fn unit_hash(name: &str) -> bool {
    name.len() == 16
        && name
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

fn cache_directory<A: Access>(access: &mut A, path: &Path) -> CacheResult<bool> {
    match regular(access, path, true) {
        Ok(_) => Ok(true),
        Err(error) if error.kind == Some(io::ErrorKind::NotFound) => Ok(false),
        Err(error) => Err(error),
    }
}

fn fingerprint_directories<A: Access>(root: &Path, access: &mut A) -> CacheResult<Vec<PathBuf>> {
    const MAX_DIRECTORIES: usize = 4096;
    let mut debug = root.to_owned();
    for part in ["engine-rust", "target", "debug"] {
        debug.push(part);
        if !cache_directory(access, &debug)? {
            return Ok(Vec::new());
        }
    }

    let legacy = debug.join(".fingerprint");
    let build = debug.join("build");
    let directory = regex::Regex::new(r"^[A-Za-z0-9_-]+-[0-9a-f]{16}$")
        .map_err(|_| CacheError::new("validation"))?;
    let package =
        regex::Regex::new(r"^[A-Za-z0-9_-]+$").map_err(|_| CacheError::new("validation"))?;
    let mut scanned = 0;
    let mut fingerprints = Vec::new();
    let mut count = || {
        scanned += 1;
        if scanned > MAX_DIRECTORIES {
            return Err(CacheError::new("directories"));
        }
        Ok(())
    };
    if cache_directory(access, &legacy)? {
        for entry in fs::read_dir(legacy)? {
            count()?;
            let entry = entry?;
            if directory.is_match(&entry.file_name().to_string_lossy()) {
                let path = entry.path();
                regular(access, &path, true)?;
                fingerprints.push(path);
            }
        }
    }
    if cache_directory(access, &build)? {
        for entry in fs::read_dir(build)? {
            count()?;
            let entry = entry?;
            if !package.is_match(&entry.file_name().to_string_lossy()) {
                continue;
            }
            let path = entry.path();
            regular(access, &path, true)?;
            for unit in fs::read_dir(path)? {
                count()?;
                let unit = unit?;
                if !unit_hash(&unit.file_name().to_string_lossy()) {
                    continue;
                }
                let path = unit.path();
                regular(access, &path, true)?;
                let fingerprint = path.join("fingerprint");
                if cache_directory(access, &fingerprint)? {
                    fingerprints.push(fingerprint);
                }
            }
        }
    }
    Ok(fingerprints)
}

pub fn sanitize_with<A: Access>(
    root: &Path,
    seen: &mut Seen,
    access: &mut A,
    limits: Limits,
    platform: &str,
) -> CacheResult<u64> {
    let member = regex::Regex::new(r"^output-[A-Za-z0-9_-]{1,160}$")
        .map_err(|_| CacheError::new("validation"))?;
    let mut removed = 0;
    let mut files = 0;
    let mut total = 0;
    for path in fingerprint_directories(root, access)? {
        for (index, entry) in fs::read_dir(path)?.enumerate() {
            if index >= 512 {
                return Err(CacheError::new("members"));
            }
            let entry = entry?;
            if !member.is_match(&entry.file_name().to_string_lossy()) {
                continue;
            }
            files += 1;
            if files > 512 {
                return Err(CacheError::new("files"));
            }
            let path = entry.path();
            let before = regular(access, &path, false)?;
            if before.size > limits.bytes || before.size > limits.total - total {
                return Err(CacheError::new("bytes"));
            }
            if seen.get(&path) == Some(&identity(&before, platform)) {
                continue;
            }
            total += before.size;
            access.before(Step::Read, &path)?;
            let mut file = File::open(&path)?;
            if identity(&access.file(&file)?, platform) != identity(&before, platform) {
                return Err(CacheError::new("identity"));
            }
            let mut raw = Vec::new();
            Read::by_ref(&mut file)
                .take(limits.bytes + 1)
                .read_to_end(&mut raw)?;
            drop(file);
            if raw.len() as u64 != before.size {
                return Err(CacheError::new("size"));
            }
            let mut kept = Vec::new();
            let mut count = 0;
            for line in raw.split_inclusive(|byte| *byte == b'\n') {
                let text = std::str::from_utf8(line).map_err(|_| CacheError::new("encoding"))?;
                let event = if text.trim_start().starts_with('{') {
                    Some(json(line)?)
                } else {
                    None
                };
                if event
                    .as_ref()
                    .is_some_and(|v| v["target"] == TARGET && v["level"] == "INFO")
                {
                    count += 1;
                } else {
                    if line.len() > limits.line {
                        return Err(CacheError::new("line"));
                    }
                    kept.extend_from_slice(line);
                }
            }
            if count > 0 {
                replace(&path, &kept, &before, access, platform)?;
                removed += count;
            }
            let current = regular(access, &path, false)?;
            if count == 0 && identity(&current, platform) != identity(&before, platform) {
                return Err(CacheError::new("identity"));
            }
            seen.insert(path, identity(&current, platform));
        }
    }
    Ok(removed)
}
