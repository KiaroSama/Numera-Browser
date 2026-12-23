use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CleanupOperation {
    Unlink,
    Rmdir,
    Scandir,
    Islink,
    Unknown,
}
impl CleanupOperation {
    pub fn from_name(name: &str) -> Self {
        match name {
            "unlink" => Self::Unlink,
            "rmdir" => Self::Rmdir,
            "scandir" => Self::Scandir,
            "islink" => Self::Islink,
            _ => Self::Unknown,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Unlink => "unlink",
            Self::Rmdir => "rmdir",
            Self::Scandir => "scandir",
            Self::Islink => "islink",
            Self::Unknown => "unknown",
        }
    }
}
pub struct CleanupFault {
    pub operation: CleanupOperation,
    pub error: io::Error,
    pub winerror: Option<u32>,
}
#[derive(Debug)]
pub struct CleanupDiagnostic {
    pub operation: CleanupOperation,
    pub errno: Option<i32>,
    pub winerror: Option<u32>,
    pub kind: &'static str,
    pub readonly: bool,
    pub reparse: bool,
}
impl std::fmt::Display for CleanupDiagnostic {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Owned temp cleanup failed operation={} errno={} winerror={} kind={} readonly={} reparse={}",
            self.operation.name(),
            self.errno.map_or_else(|| "None".into(), |n| n.to_string()),
            self.winerror
                .map_or_else(|| "None".into(), |n| n.to_string()),
            self.kind,
            self.readonly,
            self.reparse
        )
    }
}
fn cleanup_fault(operation: CleanupOperation, error: io::Error) -> CleanupFault {
    #[cfg(windows)]
    let winerror = error.raw_os_error().and_then(|n| u32::try_from(n).ok());
    #[cfg(not(windows))]
    let winerror = None;
    CleanupFault {
        operation,
        error,
        winerror,
    }
}
/// Filesystem operations are observable without exposing paths or OS exception
/// strings in diagnostics. The first failure is returned exactly once.
pub fn remove_owned_with(
    path: &Path,
    mut before: impl FnMut(CleanupOperation, &Path) -> std::result::Result<(), CleanupFault>,
    mut emit: impl FnMut(CleanupDiagnostic),
) -> io::Result<()> {
    fn remove(
        path: &Path,
        before: &mut impl FnMut(CleanupOperation, &Path) -> std::result::Result<(), CleanupFault>,
    ) -> std::result::Result<(), (CleanupFault, Option<Box<fs::Metadata>>)> {
        let metadata = fs::symlink_metadata(path)
            .map_err(|e| (cleanup_fault(CleanupOperation::Islink, e), None))?;
        before(CleanupOperation::Islink, path)
            .map_err(|e| (e, Some(Box::new(metadata.clone()))))?;
        if metadata.is_dir() && !metadata.file_type().is_symlink() {
            before(CleanupOperation::Scandir, path)
                .map_err(|e| (e, Some(Box::new(metadata.clone()))))?;
            let entries = fs::read_dir(path).map_err(|e| {
                (
                    cleanup_fault(CleanupOperation::Scandir, e),
                    Some(Box::new(metadata.clone())),
                )
            })?;
            for entry in entries {
                let entry = entry.map_err(|e| {
                    (
                        cleanup_fault(CleanupOperation::Scandir, e),
                        Some(Box::new(metadata.clone())),
                    )
                })?;
                remove(&entry.path(), before)?;
            }
            before(CleanupOperation::Rmdir, path)
                .map_err(|e| (e, Some(Box::new(metadata.clone()))))?;
            Ok(())
        } else {
            before(CleanupOperation::Unlink, path)
                .map_err(|e| (e, Some(Box::new(metadata.clone()))))?;
            Ok(())
        }
    }
    let result = remove(path, &mut before).and_then(|()| {
        let metadata = fs::symlink_metadata(path)
            .map_err(|e| (cleanup_fault(CleanupOperation::Islink, e), None))?;
        let result = if metadata.is_dir() && !metadata.file_type().is_symlink() {
            fs::remove_dir_all(path)
        } else {
            fs::remove_file(path)
        };
        result.map_err(|e| {
            (
                cleanup_fault(CleanupOperation::Unknown, e),
                Some(Box::new(metadata)),
            )
        })
    });
    match result {
        Ok(()) => Ok(()),
        Err((fault, metadata)) => {
            let kind = metadata.as_ref().map_or("unknown", |m| {
                if m.is_file() {
                    "file"
                } else if m.is_dir() {
                    "directory"
                } else if m.file_type().is_symlink() {
                    "link"
                } else {
                    "other"
                }
            });
            let readonly = metadata
                .as_ref()
                .is_some_and(|m| m.permissions().readonly());
            #[cfg(windows)]
            let reparse = {
                use std::os::windows::fs::MetadataExt;
                metadata
                    .as_ref()
                    .is_some_and(|m| m.file_attributes() & 0x400 != 0)
            };
            #[cfg(not(windows))]
            let reparse = metadata
                .as_ref()
                .is_some_and(|m| m.file_type().is_symlink());
            emit(CleanupDiagnostic {
                operation: fault.operation,
                errno: fault.error.raw_os_error(),
                winerror: fault.winerror,
                kind,
                readonly,
                reparse,
            });
            Err(fault.error)
        }
    }
}
#[derive(Clone, Copy)]
pub struct TimeoutObservation {
    pub elapsed: Duration,
    pub silence: Duration,
    pub wall: Duration,
    pub idle: Duration,
}
impl TimeoutObservation {
    pub fn message(self) -> String {
        format!(
            "Verification timeout wall_expired={} idle_expired={} elapsed={:.3}s silence={:.3}s wall={:.3}s idle={:.3}s",
            self.elapsed >= self.wall,
            self.silence >= self.idle,
            self.elapsed.as_secs_f64(),
            self.silence.as_secs_f64(),
            self.wall.as_secs_f64(),
            self.idle.as_secs_f64()
        )
    }
}
/// A timeout remains the primary result only after tree/pipe/resource proof.
/// Uncertain resources retain the owned directory and the timeout is recorded
/// before cleanup diagnostics can supersede it.
pub fn finish_timeout(
    fixture: Fixture,
    timeout: TimeoutObservation,
    resources: std::result::Result<
        numera_core::ownership::resources::ResourceEvidence,
        numera_core::ownership::resources::ResourceFailure,
    >,
    mut emit: impl FnMut(String),
) -> Result<()> {
    emit(timeout.message());
    emit("Owned verification phase=settle-tree".into());
    resources?;
    remove_owned_with(
        fixture.path(),
        |_, _| Ok(()),
        |diagnostic| emit(diagnostic.to_string()),
    )?;
    fail("Migration command exceeded wall/idle budget")
}

/// Native per-source reports enumerate actual test identities. A whole-module
/// compile-time exclusion is accepted only for the two reviewed POSIX-only
/// source domains on Windows; mixed modules still require real passing cases.
pub fn verify_modules(
    expected: &BTreeMap<String, std::collections::BTreeSet<String>>,
    rows: &Value,
    platform: &str,
) -> Result<Value> {
    let rows = rows
        .as_array()
        .ok_or("Source module report is not an array")?;
    let mut seen = std::collections::BTreeSet::new();
    let mut passed = 0;
    let mut limits = 0;
    for row in rows {
        let module = row["module"].as_str().ok_or("Reported module missing")?;
        let wanted = expected
            .get(module)
            .ok_or("Unexpected verification report module")?;
        if !seen.insert(module.to_owned()) {
            return fail("Duplicate verification report module");
        }
        let cases = row["cases"].as_array().ok_or("Reported cases missing")?;
        let mut names = std::collections::BTreeSet::new();
        let mut module_passed = 0;
        let mut excluded = Vec::new();
        for case in cases {
            let id = case["id"].as_str().ok_or("Reported case ID missing")?;
            if !wanted.contains(id) || !names.insert(id.to_owned()) {
                return fail("Unknown or duplicate verification case");
            }
            match case["status"].as_str() {
                Some("passed") => {
                    passed += 1;
                    module_passed += 1;
                }
                Some("cfg-excluded") => {
                    excluded.push(
                        case["reason"]
                            .as_str()
                            .ok_or("Compile-time exclusion reason missing")?,
                    );
                    limits += 1;
                }
                _ => return fail("Verification case failed,skipped or did not execute"),
            }
        }
        if &names != wanted {
            return fail("Maintained source case omitted from report");
        }
        if module_passed == 0 {
            let allowed = match (platform, module) {
                ("win32", "test_posix_observation_errors") => {
                    Some("POSIX process-group observation")
                }
                ("win32", "test_shell_death_cleanup") => {
                    Some("Windows owns the engine through a job object")
                }
                _ => None,
            };
            if allowed.is_none_or(|reason| {
                excluded.is_empty() || excluded.iter().any(|s| !s.contains(reason))
            }) {
                return fail(
                    "Whole-module exclusion waived a mixed-platform or required source suite",
                );
            }
        } else if !excluded.is_empty() {
            return fail("Partial runtime omissions are not native passing evidence");
        }
    }
    if seen != expected.keys().cloned().collect() {
        return fail("Maintained source suite missing from report");
    }
    Ok(json!({"passed":passed,"explicit_limits":limits,"suites":seen.len()}))
}
