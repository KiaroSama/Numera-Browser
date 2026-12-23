use super::*;

fn rust_path(text: &str) -> Result<String> {
    let quoted = text
        .strip_prefix('"')
        .and_then(|s| s.strip_suffix('"'))
        .ok_or("Invalid Rust path representation")?;
    let mut result = String::new();
    let mut chars = quoted.chars();
    while let Some(ch) = chars.next() {
        if ch != '\\' {
            if ch == '"' {
                return fail("Invalid Rust path representation");
            }
            result.push(ch);
            continue;
        }
        let escaped = chars.next().ok_or("Invalid Rust path escape")?;
        result.push(match escaped {
            '"' => '"',
            '\\' => '\\',
            'n' => '\n',
            't' => '\t',
            'r' => '\r',
            '0' => '\0',
            'u' => {
                if chars.next() != Some('{') {
                    return fail("Invalid Rust scalar");
                }
                let mut digits = String::new();
                loop {
                    let digit = chars.next().ok_or("Invalid Rust scalar")?;
                    if digit == '}' {
                        break;
                    }
                    if digits.len() >= 6 || !digit.is_ascii_hexdigit() {
                        return fail("Invalid Rust scalar");
                    }
                    digits.push(digit);
                }
                char::from_u32(u32::from_str_radix(&digits, 16)?).ok_or("Invalid Rust scalar")?
            }
            _ => return fail("Invalid Rust path escape"),
        });
    }
    Ok(result)
}
pub struct Projection {
    manifest: String,
    debug_directory: PathBuf,
    index: usize,
    archive: Option<String>,
    start: Option<u64>,
    end: Option<u64>,
    markers: usize,
    artifacts: usize,
    fresh: bool,
    invalid: bool,
    finished: bool,
    testing: bool,
    clock: Box<dyn FnMut() -> u64>,
    pub events: Vec<String>,
    pending: [Vec<u8>; 2],
    overflow: [bool; 2],
    pub received: bool,
}
impl Projection {
    pub fn new(root: &Path, index: usize) -> Self {
        let started = Instant::now();
        Self::with_clock(root, index, move || {
            u64::try_from(started.elapsed().as_nanos()).unwrap_or(u64::MAX)
        })
    }
    pub fn with_clock(root: &Path, index: usize, clock: impl FnMut() -> u64 + 'static) -> Self {
        Self {
            manifest: root
                .join("engine-rust/Cargo.toml")
                .to_string_lossy()
                .into_owned(),
            debug_directory: root.join("engine-rust/target/debug"),
            index,
            archive: None,
            start: None,
            end: None,
            markers: 0,
            artifacts: 0,
            fresh: false,
            invalid: false,
            finished: false,
            testing: false,
            clock: Box::new(clock),
            events: Vec::new(),
            pending: Default::default(),
            overflow: [false; 2],
            received: false,
        }
    }
    pub fn line(&mut self, text: &str) {
        if self.finished || self.testing {
            self.events.push(text.into());
            return;
        }
        if text == "running 1 test" {
            self.testing = true;
            self.events.push(text.into());
            return;
        }
        if !text.trim_start().starts_with('{') {
            if text.starts_with("Owned ") || text.starts_with("Verification ") {
                self.events.push(text.into());
            }
            return;
        }
        if self.event(text).is_err() {
            self.invalid = true;
        }
    }
    fn event(&mut self, text: &str) -> Result<()> {
        if text.len() > LINE_BYTES {
            return fail("Compiler line bound exceeded");
        }
        let event = json(text.as_bytes())?;
        if !event.is_object() {
            return fail("Invalid compiler record");
        }
        if event["reason"] == "build-finished" {
            let success = event["success"]
                .as_bool()
                .ok_or("Invalid build completion")?;
            self.finished = true;
            self.invalid |= !success;
            return Ok(());
        }
        let target = &event["target"];
        if event["manifest_path"] != self.manifest
            || target["name"] != "numera_core"
            || target["kind"] != serde_json::json!(["lib"])
        {
            return Ok(());
        }
        let message = if event["reason"] == "compiler-message" {
            let message = &event["message"];
            if message["level"] != "INFO" || message["target"] != TARGET {
                return Ok(());
            }
            let Some(value) = message["fields"]["message"]
                .as_str()
                .and_then(|s| s.strip_prefix("preparing rlib to "))
            else {
                return Ok(());
            };
            let archive = rust_path(value)?;
            let path = Path::new(&archive);
            let name = path
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or("Unexpected archive path")?;
            let hash = name
                .strip_prefix("libnumera_core-")
                .and_then(|value| value.strip_suffix(".rlib"))
                .filter(|hash| unit_hash(hash))
                .ok_or("Unexpected archive name")?;
            let legacy = self.debug_directory.join("deps").join(name);
            let current = self
                .debug_directory
                .join("build/numera-core")
                .join(hash)
                .join("out")
                .join(name);
            if path != legacy && path != current {
                return fail("Unexpected archive path");
            }
            self.markers += 1;
            if self.markers != 1 || self.artifacts > 0 {
                return fail("Archive event order differs");
            }
            self.archive = Some(archive);
            let elapsed = (self.clock)();
            self.start = Some(elapsed);
            format!("event=archive-start elapsed_ns={elapsed}")
        } else if event["reason"] == "compiler-artifact" {
            if event["profile"]["test"] != false {
                return Ok(());
            }
            self.artifacts += 1;
            if self.artifacts != 1 {
                return fail("Artifact evidence differs");
            }
            self.fresh = event["fresh"]
                .as_bool()
                .ok_or("Artifact freshness missing")?;
            if self.fresh {
                return Ok(());
            }
            let start = self.start.ok_or("Archive receipt missing")?;
            let filenames = event["filenames"]
                .as_array()
                .ok_or("Archive filenames missing")?;
            if filenames
                .iter()
                .filter(|name| name.as_str() == self.archive.as_deref())
                .count()
                != 1
            {
                return fail("Archive artifact differs");
            }
            let elapsed = (self.clock)();
            if elapsed < start {
                return fail("Compiler clock differs");
            }
            self.end = Some(elapsed);
            format!(
                "event=archive-complete elapsed_ns={elapsed} archive_to_artifact_ns={}",
                elapsed - start
            )
        } else {
            return Ok(());
        };
        self.events.push(format!(
            "Historical compiler index={} {message}",
            self.index
        ));
        Ok(())
    }
    pub fn status(&self) -> &'static str {
        if self.invalid || !self.finished || self.artifacts != 1 {
            "unavailable"
        } else if self.fresh {
            "fresh"
        } else if self.markers == 1 && self.end.is_some() {
            "complete"
        } else {
            "unavailable"
        }
    }
    pub fn chunk(&mut self, index: usize, bytes: &[u8]) {
        if index >= 2 {
            self.invalid = true;
            return;
        }
        self.received = true;
        for byte in bytes {
            if *byte == b'\n' {
                if !self.overflow[index] {
                    let pending = std::mem::take(&mut self.pending[index]);
                    match std::str::from_utf8(&pending) {
                        Ok(text) => self.line(text.trim_end_matches('\r')),
                        Err(_) => self.invalid = true,
                    }
                }
                self.pending[index].clear();
                self.overflow[index] = false;
            } else if !self.overflow[index] {
                if self.pending[index].len() >= LINE_BYTES {
                    self.pending[index].clear();
                    self.overflow[index] = true;
                    self.invalid = true;
                } else {
                    self.pending[index].push(*byte);
                }
            }
        }
    }
    fn drain(&mut self) {
        for index in 0..2 {
            if !self.pending[index].is_empty() && !self.overflow[index] {
                let pending = std::mem::take(&mut self.pending[index]);
                match std::str::from_utf8(&pending) {
                    Ok(text) => self.line(text),
                    Err(_) => self.invalid = true,
                }
            }
        }
    }
}
thread_local! {static CURRENT:RefCell<Option<Rc<RefCell<Projection>>>>=const{RefCell::new(None)};}
pub fn observe_current(index: usize, bytes: &[u8]) {
    CURRENT.with(|slot| {
        if let Some(current) = slot.borrow().as_ref() {
            current.borrow_mut().chunk(index, bytes);
        }
    })
}
pub fn active() -> bool {
    CURRENT.with(|slot| slot.borrow().is_some())
}
pub fn environment(parent: &BTreeMap<String, String>, enabled: bool) -> BTreeMap<String, String> {
    let mut value = parent.clone();
    if enabled {
        value.retain(|key, _| !key.starts_with("RUSTC_LOG"));
        value.extend([
            ("RUSTC_LOG".into(), format!("{TARGET}=info")),
            ("RUSTC_LOG_FORMAT_JSON".into(), "1".into()),
            ("RUSTC_LOG_COLOR".into(), "never".into()),
        ]);
    }
    value
}
pub fn configure(command: &mut Command, enabled: bool) {
    if !enabled {
        return;
    }
    let mut names = std::env::vars_os()
        .map(|(name, _)| name)
        .chain(command.get_envs().map(|(name, _)| name.to_owned()))
        .filter(|name| name.to_string_lossy().starts_with("RUSTC_LOG"))
        .collect::<Vec<_>>();
    names.sort();
    names.dedup();
    for name in names {
        command.env_remove(name);
    }
    command
        .env("RUSTC_LOG", format!("{TARGET}=info"))
        .env("RUSTC_LOG_FORMAT_JSON", "1")
        .env("RUSTC_LOG_COLOR", "never");
}
pub struct Scope {
    projection: Rc<RefCell<Projection>>,
    old: Option<Rc<RefCell<Projection>>>,
    enabled: bool,
}
impl Scope {
    pub fn new(root: &Path, index: usize, enabled: bool) -> Self {
        let projection = Rc::new(RefCell::new(Projection::new(root, index)));
        let old = if enabled {
            CURRENT.with(|slot| slot.replace(Some(projection.clone())))
        } else {
            None
        };
        Self {
            projection,
            old,
            enabled,
        }
    }
    pub fn with_projection(projection: Projection, enabled: bool) -> Self {
        let projection = Rc::new(RefCell::new(projection));
        let old = if enabled {
            CURRENT.with(|slot| slot.replace(Some(projection.clone())))
        } else {
            None
        };
        Self {
            projection,
            old,
            enabled,
        }
    }
    pub fn line(&self, text: &str) {
        if self.enabled {
            self.projection.borrow_mut().line(text);
        }
    }
    pub fn captured(&self, stdout: &[u8], stderr: &[u8]) {
        if self.enabled && !self.projection.borrow().received {
            // Buffered command output cannot establish receipt timing. Preserve
            // semantic libtest evidence while marking compiler timing unavailable.
            let mut projection = self.projection.borrow_mut();
            projection.invalid = true;
            for raw in [stdout, stderr] {
                for text in String::from_utf8_lossy(raw).lines() {
                    if projection.testing
                        || text == "running 1 test"
                        || text.starts_with("Owned ")
                        || text.starts_with("Verification ")
                    {
                        projection.line(text);
                    }
                }
            }
        }
    }
    pub fn finish<T>(
        self,
        result: Result<T>,
        cleanup: CacheResult<u64>,
    ) -> (Result<T>, Vec<String>) {
        if !self.enabled {
            return (result, Vec::new());
        }
        let mut projection = self.projection.borrow_mut();
        projection.drain();
        let removed = match &cleanup {
            Ok(removed) => *removed,
            Err(error) => {
                let index = projection.index;
                projection.events.push(format!("Historical compiler index={index} status=cache-cleanup-failed cause={} errno={} winerror={}",error.cause,error.errno,error.winerror));
                0
            }
        };
        let index = projection.index;
        let status = projection.status();
        projection.events.push(format!("Historical compiler index={index} status={status} coverage=receipt-interval-not-exclusive-compiler cache_records_removed={removed}"));
        let events = std::mem::take(&mut projection.events);
        drop(projection);
        let result = match result {
            Err(original) => Err(original),
            Ok(value) => cleanup
                .map(|_| value)
                .map_err(|error| Box::new(error) as Box<dyn std::error::Error + Send + Sync>),
        };
        (result, events)
    }
}
impl Drop for Scope {
    fn drop(&mut self) {
        if self.enabled {
            CURRENT.with(|slot| {
                slot.replace(self.old.take());
            });
        }
    }
}
pub fn cache_policy(steps: &Value) -> Result<()> {
    let caches = steps
        .as_array()
        .ok_or("Steps missing")?
        .iter()
        .filter(|step| {
            step["uses"]
                .as_str()
                .is_some_and(|name| name.starts_with("Swatinem/rust-cache@"))
        })
        .collect::<Vec<_>>();
    if caches.len() != 1 {
        return fail("Historical compiler diagnostics must not enter Windows caches");
    }
    let options = &caches[0]["with"];
    let legacy = options
        == &serde_json::json!({"workspaces":"engine-rust","save-if":"${{ runner.os != 'Windows' }}"});
    let modern = options.as_object().is_some_and(|v| v.len() == 3)
        && options["save-if"] == false
        && options["cache-workspace-crates"] == false
        && options["workspaces"].as_str().is_some_and(|paths| {
            paths.lines().collect::<std::collections::BTreeSet<_>>()
                == std::collections::BTreeSet::from(["engine-rust", "tools/xtask"])
        });
    if !legacy && !modern {
        return fail("Historical compiler diagnostics must not enter Windows caches");
    }
    Ok(())
}
