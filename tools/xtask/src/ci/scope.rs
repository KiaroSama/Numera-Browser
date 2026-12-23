//! Native source inventory, durable partition checkpoints and scanner scope.
use super::{Result, capture, decode, fail, git, regular};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    ffi::OsString,
    fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

mod checkpoint;
mod runner;
pub use checkpoint::{
    Checkpoint, ModuleResult, execute_block, read_checkpoint, save, source_checkpoint,
};
pub use runner::{
    capture_native_phase, native_command, native_phase, report_directory, report_directory_with,
    seam, source_run, verify_report, verify_report_with,
};
pub const SCANNER_CONFIG_SHA256: &str =
    "e163e53b9e7e8a8511e77271e2b323ed057759542a6d988258afe3a1fa329caf";
pub const REVIEWED_RULES_SHA256: &str =
    "e8bacdc1cbd76ae1495ef4ec5a917030761093f793dc4a89bb512671600c5ca6";
const SIGNING_FIXTURE_DIRECTORY: &str = "tools/xtask/tests/fixtures/windows-signing";
const SIGNING_FIXTURE_RECORD: &str =
    "9373b346cbc88ab826f9fb59d526c96f3cd3aa720fa5a513958cdbfb632400ae";
const SIGNING_FIXTURES: [(&str, &str, u64); 2] = [
    (
        "public-fixture.der",
        "8fedb7633c7d447b6607375392c9bb02b549ed7c5fbaf7b562312f50d1edd7db",
        802,
    ),
    (
        "public-fixture.pfx",
        "4bc4ea7fa927262945f0eed6418d1a60b7f43e69d773007c79e6c7d129480782",
        2563,
    ),
];

fn signing_material(path: &Path) -> bool {
    path.extension()
        .and_then(|value| value.to_str())
        .is_some_and(|value| ["der", "pfx", "p12"].contains(&value.to_ascii_lowercase().as_str()))
}
fn validate_signing_fixture(path: &Path) -> Result<()> {
    let parent = path.parent().ok_or("Binary fixture parent missing")?;
    let name = path
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or("Signing fixture name is not UTF8")?;
    let (_, expected, length) = SIGNING_FIXTURES
        .iter()
        .find(|(allowed, _, _)| name == *allowed && parent.ends_with(SIGNING_FIXTURE_DIRECTORY))
        .ok_or("Unregistered binary signing material in tracked verification scope")?;
    regular(path, false)?;
    let record = parent.join("provenance.json");
    regular(&record, false)?;
    if fs::metadata(&record)?.len() > 16384 || super::digest(&record)? != SIGNING_FIXTURE_RECORD {
        return fail("Public signing fixture record differs from the reviewed pin");
    }
    let provenance: Value = decode(&fs::read(record)?)?;
    if provenance["schema"] != 1
        || provenance["files"]
            .as_object()
            .is_none_or(|files| files.len() != SIGNING_FIXTURES.len())
        || SIGNING_FIXTURES.iter().any(|(file, hash, size)| {
            provenance["files"][*file]["sha256"] != *hash
                || provenance["files"][*file]["bytes"] != *size
        })
        || fs::metadata(path)?.len() != *length
        || super::digest(path)? != *expected
    {
        return fail("Public signing fixture bytes differ from the reviewed pin");
    }
    Ok(())
}
fn validate_signing_directory(root: &Path) -> Result<()> {
    let directory = root.join(SIGNING_FIXTURE_DIRECTORY);
    if directory.exists() {
        for entry in fs::read_dir(directory)? {
            let path = entry?.path();
            if signing_material(&path) {
                validate_signing_fixture(&path)?;
            }
        }
    }
    Ok(())
}
fn validate_tracked_signing(root: &Path, path: &Path) -> Result<()> {
    let relative = path.strip_prefix(root)?;
    if !SIGNING_FIXTURES
        .iter()
        .any(|(name, _, _)| relative == Path::new(SIGNING_FIXTURE_DIRECTORY).join(name))
    {
        return fail("Signing material is outside its exact reviewed tracked path");
    }
    validate_signing_fixture(path)
}

/// Validate signing material at every path and revision before a history scan.
/// Current checkout validation alone cannot see an unknown blob later restored
/// to approved fixture bytes, or a deleted signing fixture directory.
pub fn history_signing_material(root: &Path) -> Result<usize> {
    use super::{gitleaks_contract as contract, release_signing};
    fn checked(root: &Path, args: &[&str], bytes: usize) -> Result<Vec<u8>> {
        let result = capture(
            Command::new("git")
                .arg("-C")
                .arg(root)
                .args(args)
                .env("GIT_NO_REPLACE_OBJECTS", "1")
                .env("GIT_CONFIG_NOSYSTEM", "1")
                .env(
                    "GIT_CONFIG_GLOBAL",
                    if cfg!(windows) { "NUL" } else { "/dev/null" },
                ),
            Duration::from_secs(30),
            Duration::from_secs(30),
            bytes,
        )?;
        if result.exit != 0 || !result.stderr.is_empty() {
            return fail("Signing-material Git history producer failed");
        }
        Ok(result.stdout)
    }
    if checked(root, &["rev-parse", "--is-shallow-repository"], 1024)? != b"false\n" {
        return fail("Complete signing-material history is unavailable");
    }
    let head = checked(root, &["rev-parse", "--verify", "HEAD^{commit}"], 1024)?;
    if head.len() != 41
        || head.last() != Some(&b'\n')
        || !std::str::from_utf8(&head[..40]).is_ok_and(super::canonical_sha)
    {
        return fail("Signing-material history has no canonical committed head");
    }
    let output = checked(
        root,
        &[
            "log",
            "--all",
            "--raw",
            "-z",
            "--no-abbrev",
            "--format=",
            "--full-history",
            "--root",
            "-m",
            "--no-renames",
            "--no-relative",
            "--no-notes",
            "--no-ext-diff",
            "--no-textconv",
            "--ignore-submodules=all",
            "--",
            ":(icase,glob)**/*.pfx",
            ":(icase,glob)**/*.p12",
            ":(icase,glob)**/*.der",
            "tools/xtask/tests/fixtures/windows-signing/provenance.json",
        ],
        contract::HISTORY_BYTES,
    )?;
    let records = contract::history_records(&output)
        .map_err(|error| std::io::Error::other(error.to_string()))?;
    let mut queries = BTreeSet::new();
    let mut environment = std::env::vars_os()
        .filter_map(|(key, value)| Some((key.into_string().ok()?, value.into_string().ok()?)))
        .collect();
    environment = release_signing::tool_environment(&environment, "git");
    environment.insert("GIT_NO_REPLACE_OBJECTS".into(), "1".into());
    environment.insert("GIT_CONFIG_NOSYSTEM".into(), "1".into());
    environment.insert(
        "GIT_CONFIG_GLOBAL".into(),
        if cfg!(windows) { "NUL" } else { "/dev/null" }.into(),
    );
    for (path, old, new) in records {
        for oid in [old, new] {
            if oid.bytes().any(|byte| byte != b'0') && queries.insert((path.clone(), oid.clone())) {
                let packet = release_signing::execute_bounded(
                    &release_signing::ToolRequest {
                        program: "git".into(),
                        args: vec![
                            "-C".into(),
                            root.into(),
                            "cat-file".into(),
                            "--batch".into(),
                        ],
                        environment: environment.clone(),
                        input: format!("{oid}\n").into_bytes(),
                        seconds: 15,
                    },
                    16_384,
                )?;
                if packet.exit != 0 || !packet.stderr.is_empty() {
                    return fail("Historical signing-material blob read failed");
                }
                contract::history_blob(&path, &oid, &packet.stdout)
                    .map_err(|error| std::io::Error::other(error.to_string()))?;
            }
        }
    }
    Ok(queries.len())
}

pub fn counted_tests(text: &str, expected: usize, exit: i32) -> Result<()> {
    counted_tests_format(text, expected, exit, false)
}
pub fn counted_tests_format(text: &str, expected: usize, exit: i32, wasm: bool) -> Result<()> {
    let names = text
        .lines()
        .filter_map(|line| {
            line.strip_prefix("test ")
                .and_then(|line| line.rsplit_once(" ... "))
        })
        .map(|(name, _)| name.to_owned())
        .collect::<Vec<_>>();
    if expected == 0
        || names.len() != expected
        || names.iter().collect::<BTreeSet<_>>().len() != expected
    {
        return fail("Test report did not run exactly the maintained case inventory");
    }
    let mut evidence = if wasm {
        super::evidence::Current::wasm(names)?
    } else {
        super::evidence::Current::new(names)?
    };
    for line in text.lines() {
        evidence.accept(line);
    }
    evidence.verify(exit)
}

pub fn targets(root: &Path) -> Result<Vec<String>> {
    let mut result = Vec::new();
    for entry in fs::read_dir(root.join("engine-rust/tests"))? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().is_some_and(|extension| extension == "rs") {
            regular(&path, false)?;
            result.push(
                path.file_stem()
                    .and_then(|name| name.to_str())
                    .ok_or("Native target is not Unicode")?
                    .into(),
            );
        } else if path.is_dir() && path.join("main.rs").exists() {
            return fail("Nested Cargo entry points require explicit tier mapping");
        }
    }
    result.sort();
    if result.is_empty() {
        return fail("Native verification inventory is empty");
    }
    Ok(result)
}
pub fn target_registration(discovered: &[String]) -> Result<()> {
    let expected: BTreeSet<String> = serde_json::from_str(include_str!("native-targets.json"))?;
    let actual = discovered
        .iter()
        .filter(|name| !name.starts_with("source_"))
        .cloned()
        .collect::<BTreeSet<_>>();
    if actual != expected || discovered.iter().collect::<BTreeSet<_>>().len() != discovered.len() {
        return fail("Rust integration suite discovery changed; map its source oracle and CI tier");
    }
    Ok(())
}
pub fn inventory(root: &Path) -> Result<Value> {
    let targets = targets(root)?;
    let source = targets
        .iter()
        .filter(|name| name.starts_with("source_"))
        .collect::<Vec<_>>();
    if source.is_empty() {
        return fail("Native source-case inventory is empty");
    }
    Ok(
        json!({"schema":1,"native":targets,"source":source,"dashboard":"dashboard/Cargo.toml","desktop":"desktop/src-tauri/Cargo.toml","build_tooling":"tools/xtask/Cargo.toml"}),
    )
}
pub fn partition(modules: &[String], index: usize, count: usize) -> Result<Vec<String>> {
    if !(1..=4).contains(&count) || index >= count {
        return fail("Invalid source verification partition");
    }
    if modules.iter().collect::<BTreeSet<_>>().len() != modules.len() {
        return fail("Source inventory contains duplicate modules");
    }
    let selected = modules
        .iter()
        .skip(index)
        .step_by(count)
        .cloned()
        .collect::<Vec<_>>();
    if selected.is_empty() {
        return fail("Source verification partition is empty");
    }
    Ok(selected)
}
pub fn notices(modules: &[String]) -> Result<Vec<Vec<String>>> {
    let pattern = regex::Regex::new(r"^(?:source_|test_)[A-Za-z0-9_]+(?:\.rs|\.py)?$")?;
    if modules.iter().any(|name| !pattern.is_match(name)) {
        return fail("Source diagnostic module name is invalid");
    }
    Ok(modules
        .chunks(modules.len().div_ceil(10).max(1))
        .map(|names| names.to_vec())
        .collect())
}
pub fn tracked(root: &Path) -> Result<Vec<PathBuf>> {
    let bytes = git(root, &["ls-files", "-z"])?;
    let result = std::str::from_utf8(&bytes)?
        .split('\0')
        .filter(|name| !name.is_empty())
        .map(|name| root.join(name))
        .collect::<Vec<_>>();
    if result.is_empty() {
        return fail("Tracked verification scope is empty");
    }
    Ok(result)
}
pub fn check_utf8(paths: &[PathBuf]) -> Result<usize> {
    let binary = [
        "png", "ico", "jpg", "jpeg", "gif", "webp", "woff", "woff2", "ttf", "otf", "zip", "gz",
        "zst", "whl", "exe", "dll", "mmdb", "wasm",
    ];
    let mut checked = 0;
    for path in paths {
        if signing_material(path) {
            validate_signing_fixture(path)?;
            checked += 1;
            continue;
        }
        if path
            .extension()
            .and_then(|value| value.to_str())
            .is_some_and(|value| binary.contains(&value.to_ascii_lowercase().as_str()))
        {
            continue;
        }
        std::str::from_utf8(&fs::read(path)?)?;
        checked += 1;
    }
    Ok(checked)
}
pub fn stage_tracked(root: &Path, destination: &Path) -> Result<usize> {
    if destination.exists() {
        return fail("Tracked secret scan requires a new empty destination");
    }
    validate_signing_directory(root)?;
    let paths = tracked(root)?;
    for source in &paths {
        regular(source, false)?;
        if signing_material(source) {
            validate_tracked_signing(root, source)?;
        }
    }
    fs::create_dir_all(destination)?;
    let result = (|| {
        for source in &paths {
            regular(source, false)?;
            let target = destination.join(source.strip_prefix(root)?);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(source, target)?;
        }
        // Validate the actual scanner input again after publication, so a
        // source changed between the first hash and its copy cannot be hidden
        // behind the exact public-fixture filename exception.
        validate_signing_directory(destination)?;
        for source in &paths {
            if signing_material(source) {
                validate_tracked_signing(
                    destination,
                    &destination.join(source.strip_prefix(root)?),
                )?;
            }
        }
        Ok(paths.len())
    })();
    if result.is_err() {
        fs::remove_dir_all(destination)?;
    }
    result
}
pub fn sanitize_scanner(text: &str) -> Result<String> {
    let mut blocks = Vec::<String>::new();
    let mut current = String::new();
    for line in text.split_inclusive('\n') {
        if line.starts_with("[[") && !current.is_empty() {
            blocks.push(std::mem::take(&mut current));
        }
        current.push_str(line);
    }
    blocks.push(current);
    let paths = regex::Regex::new(r"(?m)^\s*paths\s*=")?;
    let filtered = blocks
        .into_iter()
        .filter(|block| !(block.starts_with("[[rules.allowlists]]") && paths.is_match(block)))
        .collect::<String>();
    let inherited =
        regex::Regex::new(r"(?ms)^([ \t]*)paths = \[[ \t]*\r?\n.*?^[ \t]*\][ \t]*\r?$")?;
    if inherited.find_iter(&filtered).count() != 1 {
        return fail("Official scanner exclusion layout changed; inspect before scanning");
    }
    Ok(inherited.replace(&filtered, "${1}paths = []").into_owned())
}
pub fn prepare_secret_config(root: &Path, base: &Path, destination: &Path) -> Result<()> {
    prepare_secret_config_checked(root, base, destination, SCANNER_CONFIG_SHA256)
}
pub fn prepare_secret_config_checked(
    root: &Path,
    base: &Path,
    destination: &Path,
    expected_sha: &str,
) -> Result<()> {
    if destination.exists() {
        return fail("Scanner configuration destination must be new");
    }
    validate_signing_directory(root)?;
    let data = fs::read(base)?;
    if super::sha(&data) != expected_sha {
        return fail("Official scanner configuration checksum mismatch");
    }
    let text = sanitize_scanner(std::str::from_utf8(&data)?)?;
    let template = fs::read_to_string(root.join("scripts/ci/gitleaks.toml"))?;
    if super::sha(template.as_bytes()) != REVIEWED_RULES_SHA256
        || template.matches("useDefault = true").count() != 1
    {
        return fail("Exact reviewed scanner configuration changed");
    }
    let config = template.replace(
        "useDefault = true",
        &format!("path = {}", serde_json::to_string(&base.canonicalize()?)?),
    );
    fs::write(base, text)?;
    let mut output = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)?;
    output.write_all(config.as_bytes())?;
    output.sync_all()?;
    Ok(())
}
