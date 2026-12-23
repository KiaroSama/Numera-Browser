use super::*;

struct Access {
    fault: Option<phase::Step>,
    reads: usize,
    platform: Option<String>,
    damage: Option<String>,
}
impl Access {
    fn new() -> Self {
        Self {
            fault: None,
            reads: 0,
            platform: None,
            damage: None,
        }
    }
}
impl phase::Access for Access {
    fn before(
        &mut self,
        step: phase::Step,
        _: &Path,
    ) -> std::result::Result<(), phase::CacheError> {
        if step == phase::Step::Read {
            self.reads += 1;
        }
        if self.fault == Some(step) {
            return Err(phase::CacheError::new("os"));
        }
        Ok(())
    }
    fn path(&mut self, path: &Path) -> std::result::Result<Stat, phase::CacheError> {
        let mut stat = file_stat::path(path)?;
        if self.platform.is_some() {
            stat.changed_ns = 100;
            stat.birth_ns = if self.damage.as_deref() == Some("legacy") {
                None
            } else {
                Some(100)
            };
        }
        Ok(stat)
    }
    fn file(&mut self, file: &File) -> std::result::Result<Stat, phase::CacheError> {
        let mut stat = file_stat::file(file)?;
        if let Some(platform) = self.platform.as_deref() {
            stat.changed_ns = if platform == "win32" && self.damage.as_deref() != Some("legacy") {
                200
            } else {
                100
            };
            stat.birth_ns = if self.damage.as_deref() == Some("legacy") {
                None
            } else {
                Some(100)
            };
            if self.damage.as_deref() == Some("inode") {
                stat.inode += 1;
            }
            if self.damage.as_deref() == Some("change-time") && platform != "win32" {
                stat.changed_ns += 1;
            }
        }
        Ok(stat)
    }
}
pub(super) fn cache(damage: &str) -> TestResult {
    let tmp = Temp::new("compiler-cache")?;
    let (path, diagnostic, mut payload) = fixture(&tmp.0)?;
    let untouched = path.with_file_name("lib-numera_core.json");
    fs::write(&untouched, b"fingerprint bytes must not change")?;
    let mut access = Access::new();
    let mut limits = phase::Limits::default();
    match damage {
        "malformed" => {
            payload.extend_from_slice(b"{private malformed record\n");
            fs::write(&path, &payload)?;
        }
        "oversized" => limits.bytes = 32,
        "linked" => fs::hard_link(&path, path.with_file_name("shared-output"))?,
        "cleanup-error" => access.fault = Some(phase::Step::Read),
        _ => (),
    };
    let scope = phase::Scope::new(&tmp.0, 0, true);
    let cleaned = phase::sanitize_with(
        &tmp.0,
        &mut phase::Seen::new(),
        &mut access,
        limits,
        if cfg!(windows) { "win32" } else { "linux" },
    );
    let (result, rows) = scope.finish(Ok(()), cleaned);
    if damage == "None" {
        result?;
        assert_eq!(fs::read(&path)?, diagnostic);
        assert!(rows.iter().any(|r| r.contains("cache_records_removed=1")));
        let current = tmp.write(
            "engine-rust/target/debug/build/numera-core/0123456789abcdef/fingerprint/output-lib-numera_core",
            &payload,
        )?;
        assert_eq!(phase::sanitize(&tmp.0, &mut phase::Seen::new())?, 1);
        assert_eq!(fs::read(current)?, diagnostic);
    } else {
        assert_eq!(
            result.expect_err("uncertain compiler cache").to_string(),
            "Compiler diagnostic cache could not be sanitized"
        );
        assert_eq!(fs::read(&path)?, payload);
        let cause = match damage {
            "malformed" => "json",
            "oversized" => "bytes",
            "linked" => "ownership",
            _ => "os",
        };
        assert!(rows.iter().any(|r| r.contains(&format!(
            "status=cache-cleanup-failed cause={cause} errno=0 winerror=0"
        ))));
    }
    assert_eq!(fs::read(untouched)?, b"fingerprint bytes must not change");
    assert!(!phase::active());
    assert!(rows.iter().all(|r| !r.contains("private")));
    Ok(())
}
pub(super) fn large(kind: &str) -> TestResult {
    let tmp = Temp::new("compiler-large-cache")?;
    let (path, diagnostic, _) = fixture(&tmp.0)?;
    let mut event = trace(&tmp.0, &tmp.0.join("private.rlib"))["message"].clone();
    event["fields"]["message"] =
        format!("private payload {}", "x".repeat(phase::LINE_BYTES)).into();
    if kind == "warning" {
        event["level"] = "WARN".into();
    } else if kind == "foreign" {
        event["target"] = "unrelated::compiler".into();
    }
    let mut raw = serde_json::to_vec(&event)?;
    raw.push(b'\n');
    if kind == "malformed" {
        raw.truncate(raw.len() - 2);
        raw.push(b'\n');
    }
    assert!(raw.len() > phase::LINE_BYTES && raw.len() < phase::Limits::default().bytes as usize);
    let mut payload = diagnostic.clone();
    payload.extend(raw);
    fs::write(&path, &payload)?;
    let mut seen = phase::Seen::new();
    let scope = phase::Scope::new(&tmp.0, 0, true);
    let (result, rows) = scope.finish(Ok(()), phase::sanitize(&tmp.0, &mut seen));
    if kind == "scoped" {
        result?;
        assert_eq!(fs::read(&path)?, diagnostic);
        assert!(seen.contains_key(&path));
        assert!(rows.iter().any(|r| r.contains("cache_records_removed=1")));
    } else {
        assert!(result.is_err());
        assert_eq!(fs::read(&path)?, payload);
        assert!(seen.is_empty());
    }
    assert!(!phase::active());
    assert!(rows.iter().all(|r| !r.contains("private")));
    assert_eq!(
        fs::read_dir(path.parent().expect("cache directory"))?.count(),
        1
    );
    Ok(())
}
pub(super) fn cleanup(
    failure: bool,
    cause: &'static str,
    codes: Value,
    expected: Value,
) -> TestResult {
    let tmp = Temp::new("compiler-cleanup")?;
    let outer = phase::Scope::new(&tmp.0, usize::MAX, true);
    let scope = phase::Scope::new(&tmp.0, 0, true);
    let error = phase::CacheError::codes(cause, &codes[0], &codes[1]);
    let original: Box<dyn std::error::Error + Send + Sync> = Box::new(io::Error::new(
        io::ErrorKind::TimedOut,
        "original proof timeout",
    ));
    let address = (&*original) as *const dyn std::error::Error as *const ();
    let result = if failure { Err(original) } else { Ok(()) };
    let (result, rows) = scope.finish(result, Err(error));
    let caught = result.expect_err("cleanup failure");
    if failure {
        assert_eq!(
            (&*caught) as *const dyn std::error::Error as *const (),
            address
        );
    } else {
        assert_eq!(
            caught.to_string(),
            "Compiler diagnostic cache could not be sanitized"
        );
    }
    let expected = format!(
        "Historical compiler index=0 status=cache-cleanup-failed cause={cause} errno={} winerror={}",
        expected[0], expected[1]
    );
    assert!(rows.contains(&expected));
    assert!(rows.iter().all(|r| !r.contains("private")));
    phase::observe_current(0, b"Owned untouched subscriber\n");
    let (result, outer_rows) = outer.finish(Ok(()), Ok(0));
    result?;
    assert!(outer_rows.contains(&"Owned untouched subscriber".into()));
    assert!(!phase::active());
    Ok(())
}
pub(super) fn cache_policy(damage: &str) -> TestResult {
    let document = workflow::parse(&fs::read_to_string(
        root().join(".github/workflows/native-ci.yml"),
    )?)?;
    let mut steps = document["jobs"]["history"]["steps"].clone();
    let cache = steps
        .as_array_mut()
        .ok_or("steps missing")?
        .iter_mut()
        .find(|s| {
            s["uses"]
                .as_str()
                .is_some_and(|u| u.starts_with("Swatinem/rust-cache@"))
        })
        .ok_or("cache missing")?;
    match damage {
        "missing" => {
            cache["with"]
                .as_object_mut()
                .expect("cachewith")
                .remove("save-if");
        }
        "save" => cache["with"]["save-if"] = "true".into(),
        "workspace" => cache["with"]["cache-workspace-crates"] = "true".into(),
        _ => (),
    };
    let result = phase::cache_policy(&steps);
    if damage == "None" {
        result?;
    } else {
        assert!(
            result
                .expect_err("persistent compiler traces")
                .to_string()
                .contains("Historical compiler diagnostics must not enter Windows caches")
        );
    }
    Ok(())
}
pub(super) fn atomic(damage: &str) -> TestResult {
    let tmp = Temp::new("compiler-atomic")?;
    let (path, diagnostic, payload) = fixture(&tmp.0)?;
    let mut seen = phase::Seen::new();
    let mut access = Access::new();
    access.fault = match damage {
        "write" => Some(phase::Step::Write),
        "flush" => Some(phase::Step::Flush),
        "replace" => Some(phase::Step::Replace),
        _ => None,
    };
    let result = phase::sanitize_with(
        &tmp.0,
        &mut seen,
        &mut access,
        phase::Limits::default(),
        if cfg!(windows) { "win32" } else { "linux" },
    );
    if damage == "None" {
        assert_eq!(result?, 1);
        assert_eq!(fs::read(&path)?, diagnostic);
    } else {
        assert_eq!(result.expect_err("real atomic boundary fault").cause, "os");
        assert_eq!(fs::read(&path)?, payload);
        assert!(seen.is_empty());
    }
    assert_eq!(
        fs::read_dir(path.parent().expect("cache directory"))?.count(),
        1
    );
    Ok(())
}
pub(super) fn unchanged() -> TestResult {
    let tmp = Temp::new("compiler-unchanged")?;
    let (path, diagnostic, _) = fixture(&tmp.0)?;
    fs::write(&path, &diagnostic)?;
    let before = file_stat::path(&path)?;
    let mut access = Access::new();
    let mut seen = phase::Seen::new();
    for _ in 0..2 {
        assert_eq!(
            phase::sanitize_with(
                &tmp.0,
                &mut seen,
                &mut access,
                phase::Limits::default(),
                if cfg!(windows) { "win32" } else { "linux" }
            )?,
            0
        );
    }
    assert_eq!(access.reads, 1);
    assert_eq!(file_stat::path(&path)?, before);
    assert_eq!(fs::read(path)?, diagnostic);
    Ok(())
}
pub(super) fn unicode() -> TestResult {
    let tmp = Temp::new("compiler-unicode")?;
    let root = tmp.0.join("unicode\u{200d}path");
    for (directory, status) in [
        ("deps", "complete"),
        ("build/numera-core/0123456789abcdef/out", "complete"),
        ("build/numera-core/0123456789abcde0/out", "unavailable"),
    ] {
        let path = root
            .join("engine-rust/target/debug")
            .join(directory)
            .join("libnumera_core-0123456789abcdef.rlib");
        let mut trace = trace(&root, &path);
        let quoted =
            serde_json::to_string(&path.to_string_lossy())?.replace('\u{200d}', r"\u{200d}");
        trace["message"]["fields"]["message"] = format!("preparing rlib to {quoted}").into();
        let scope = phase::Scope::new(&root, 0, true);
        for value in [
            trace,
            artifact(&root, &path, false),
            json!({"reason":"build-finished","success":true}),
        ] {
            event(&scope, &value)?;
        }
        let (result, rows) = scope.finish(Ok(()), Ok(0));
        result?;
        assert!(
            rows.last()
                .expect("summary")
                .contains(&format!("status={status}"))
        );
        assert!(
            rows.iter()
                .all(|row| !row.contains("unicode")
                    && !row.contains(path.to_string_lossy().as_ref()))
        );
    }
    Ok(())
}
pub(super) fn stat_contract(platform: &str, damage: &str) -> TestResult {
    let tmp = Temp::new("compiler-stat")?;
    let (path, diagnostic, payload) = fixture(&tmp.0)?;
    let mut access = Access::new();
    access.platform = Some(platform.into());
    access.damage = Some(damage.into());
    let scope = phase::Scope::new(&tmp.0, 0, true);
    let cleaned = phase::sanitize_with(
        &tmp.0,
        &mut phase::Seen::new(),
        &mut access,
        phase::Limits::default(),
        platform,
    );
    let (result, _) = scope.finish(Ok(()), cleaned);
    if damage == "inode" || (damage == "change-time" && platform != "win32") {
        assert!(result.is_err());
        assert_eq!(fs::read(path)?, payload);
    } else {
        result?;
        assert_eq!(fs::read(path)?, diagnostic);
    }
    assert!(!phase::active());
    Ok(())
}
