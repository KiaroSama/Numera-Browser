use crate::fd_and_adapter::capture_initialization_diagnostic;
use crate::*;

pub(super) fn dispatch(
    mode: &str,
    args: &[String],
) -> Option<Result<i32, Box<dyn std::error::Error>>> {
    if !matches!(
        mode,
        "job-environment"
            | "--metadata"
            | "closed-writers"
            | "native-serve"
            | "partial-writer"
            | "panic-capture"
            | "damage-nested"
            | "ready"
            | "watch"
            | "emit"
            | "match-current-record"
            | "leaf"
            | "lease-leaf"
            | "plain-orphan"
            | "membership"
            | "tree"
            | "reported-tree"
            | "sleep"
    ) {
        return None;
    }
    Some(dispatch_inner(mode, args))
}

fn dispatch_inner(mode: &str, args: &[String]) -> Result<i32, Box<dyn std::error::Error>> {
    match mode {
        "job-environment" => {
            numera_core::storage::atomic::write_json(
                Path::new(&args[1]),
                &serde_json::json!({
                    "argument_key":std::env::var_os("NUMERA_JOB_ARGUMENT_KEY").is_some(),
                    "arguments_preserved":args.get(2).map(String::as_str)==Some("--pass")
                        && args.get(3).map(String::as_str)==Some("synthetic-private-child-argument")
                        && args.len()==4,
                }),
            )?;
            Ok(0)
        }
        "--metadata" => {
            println!(
                "{}",
                serde_json::json!({"backends":{"playwright":{"installed":true},"patchright":{"installed":true},"camoufox":{"installed":true},"cloak":{"installed":true}},"default_addons":[]})
            );
            Ok(0)
        }

        "closed-writers" => {
            fs::write(&args[1], std::process::id().to_string())?;
            #[cfg(unix)]
            {
                unsafe extern "C" {
                    fn close(fd: i32) -> i32;
                }
                // SAFETY: this isolated fixture owns its redirected standard
                // pipe writers and performs no further stream I/O afterwards.
                if unsafe { close(1) } != 0 || unsafe { close(2) } != 0 {
                    return Err(io::Error::last_os_error().into());
                }
            }
            #[cfg(windows)]
            {
                #[link(name = "kernel32")]
                unsafe extern "system" {
                    fn GetStdHandle(kind: u32) -> *mut std::ffi::c_void;
                    fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;
                }
                // SAFETY: two redirected owned writer handles, closed only in
                // this isolated fixture; no later stream I/O is performed.
                for kind in [(-11i32) as u32, (-12i32) as u32] {
                    let handle = unsafe { GetStdHandle(kind) };
                    if handle.is_null()
                        || handle as isize == -1
                        || unsafe { CloseHandle(handle) } == 0
                    {
                        return Err(io::Error::last_os_error().into());
                    }
                }
            }
            thread::sleep(Duration::from_secs(30));
            Ok(0)
        }
        "native-serve" => {
            let root = Path::new(&args[1]);
            let browser = numera_core::browser::runtime::Runtime {
                adapter: std::env::current_exe()?,
                cwd: root.into(),
                home: root.join("home"),
                logs: root.join("logs"),
                country: None,
                relay: None,
                binary_options: Default::default(),
                registry: None,
                deployment: None,
            };
            let environment = numera_core::native_environment::Environment {
                app: root.into(),
                home: root.join("home"),
                cwd: root.into(),
                host: "source-host".into(),
                browser,
            };
            struct Announce {
                path: std::path::PathBuf,
                bytes: Vec<u8>,
            }
            impl Write for Announce {
                fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                    self.bytes.extend_from_slice(bytes);
                    if let Ok(text) = std::str::from_utf8(&self.bytes) {
                        if let Some(address) = text
                            .strip_prefix("Numera listening on http://")
                            .and_then(|text| text.split_once('\n').map(|v| v.0))
                        {
                            fs::write(&self.path, address)?;
                        }
                    }
                    Ok(bytes.len())
                }
                fn flush(&mut self) -> io::Result<()> {
                    Ok(())
                }
            }
            let mut output = numera_core::cli::output::Output::new(
                Announce {
                    path: root.join("server-address"),
                    bytes: Vec::new(),
                },
                io::sink(),
                false,
                false,
            );
            let args =
                serde_json::json!({"command":"serve","host":"127.0.0.1","port":0,"json":false});
            Ok(numera_core::native_entry::dispatch(
                args.as_object().ok_or("arguments")?,
                &[],
                &mut output,
                environment,
                root,
                std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
                &numera_core::runtime_log::RuntimeLog::new(&root.join("logs"), "fixture-entry"),
            )?)
        }
        "partial-writer" => {
            io::stdout().write_all(b"PARTIAL")?;
            io::stdout().flush()?;
            thread::sleep(Duration::from_secs(30));
            Ok(0)
        }
        "panic-capture" => {
            use numera_core::ownership::{capture, identity, recorded_tree};
            let _ = capture_initialization_diagnostic()?;
            let handles = windows_handle_diagnostics::Attribution::before(
                Instant::now() + Duration::from_secs(4),
            );
            let before = descriptors()?;
            let mut child = Command::new(std::env::current_exe()?);
            child.arg("sleep");
            let mut born = None;
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                capture::run_observed(
                    &mut child,
                    capture::Limits {
                        wall: Duration::from_secs(2),
                        idle: Duration::from_secs(2),
                        bytes: 4096,
                        cleanup: Duration::from_secs(1),
                    },
                    || false,
                    |event, _| {
                        if let capture::Observation::Spawned { record } = event {
                            born = Some(record);
                            panic!("controlled request unwinding");
                        }
                    },
                )
            }));
            let mut record = born.ok_or("panic fixture never spawned")?;
            record["pidToken"] = record["token"].take();
            let gone = !identity::alive(
                record["pid"].as_u64().ok_or("pid")? as u32,
                record["pidToken"].as_u64(),
            )?;
            let tree_empty = recorded_tree::empty(&record)?;
            let after = descriptors()?;
            let handle_attribution = handles.on_failure(before != after);
            println!(
                "{}",
                serde_json::json!({"panicked":result.is_err(),"child_gone":gone,"tree_empty":tree_empty,"before":before,"after":after,"handle_attribution":handle_attribution})
            );
            Ok(0)
        }
        "damage-nested" => {
            let root = Path::new(&args[1]);
            let mut command = Command::new(std::env::current_exe()?);
            command.arg("leaf").arg(root.join("nested-born"));
            let child = OwnedTree::spawn(&mut command)?;
            let mut record = child.record();
            record["pidToken"] = record["token"].take();
            numera_core::storage::atomic::write_json(&root.join("escaped.json"), &record)?;
            std::mem::forget(child);
            wait(&root.join("nested-born"))?;
            let report = std::env::var_os(numera_core::ownership::unit_report::ENV)
                .ok_or("nested report missing")?;
            match args[2].as_str() {
                "missing" => fs::remove_file(report)?,
                "malformed" => fs::write(report, b"17\n")?,
                "utf8" => fs::write(report, [255])?,
                "tree" => {}
                _ => return Err(io::Error::other("unknown receipt damage").into()),
            };
            io::stdout().write_all(b"TAIL")?;
            io::stdout().flush()?;
            Ok(0)
        }
        "ready" => {
            let path = Path::new(&args[1]);
            match args[2].as_str() {
                "ok" => {
                    numera_core::storage::atomic::write_json(path, &serde_json::json!({"ok":true}))?
                }
                "locked" => numera_core::storage::atomic::write_json(
                    path,
                    &serde_json::json!({"ok":false,"kind":"locked","error":"the vault is locked"}),
                )?,
                "silent" => return Ok(3),
                "wait" => thread::sleep(Duration::from_secs(30)),
                _ => return Err(io::Error::other("Unknown readiness mode").into()),
            };
            if let Some(release) = args.get(3) {
                wait(Path::new(release))?;
            }
            Ok(args
                .get(4)
                .and_then(|value| value.parse().ok())
                .unwrap_or(0))
        }
        "watch" => {
            let parent = numera_core::ownership::parent::Monitor::from_environment()?
                .ok_or("Parent monitor not created")?;
            fs::write(&args[1], b"watching")?;
            let end = Instant::now() + Duration::from_secs(20);
            while parent.alive()? && !Path::new(&args[2]).exists() {
                if Instant::now() >= end {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "Parent fixture did not finish",
                    )
                    .into());
                }
                thread::sleep(Duration::from_millis(10));
            }
            Ok(0)
        }
        "emit" => {
            let payload = match args[1].as_str() {
                "empty" => String::new(),
                "tail" => "tail".into(),
                "unicode" => "سلام\nΩ\r\nZ\rW".into(),
                "large" => "x".repeat(200000),
                value => value.into(),
            };
            io::stdout().write_all(payload.as_bytes())?;
            io::stderr().write_all(payload.as_bytes())?;
            Ok(args[2].parse()?)
        }
        "match-current-record" => {
            let path = Path::new(&args[1]);
            wait(path)?;
            let record: serde_json::Value = serde_json::from_slice(&fs::read(path)?)?;
            let mut answers =
                vec![numera_core::ownership::recorded_tree::current_record_matches(&record)?];
            for field in ["pid", "pidToken", "group", "kind", "missing-birth"] {
                let mut wrong = record.clone();
                match field {
                    "pid" => wrong["pid"] = (std::process::id() + 1).into(),
                    "pidToken" => {
                        wrong["pidToken"] = record["pidToken"]
                            .as_u64()
                            .unwrap_or(0)
                            .wrapping_add(1)
                            .into()
                    }
                    "group" => {
                        wrong["tree"] = record["foreignTree"].clone();
                    }
                    "kind" => wrong["tree"]["kind"] = "unrelated".into(),
                    _ => wrong["pidToken"] = serde_json::Value::Null,
                }
                answers
                    .push(numera_core::ownership::recorded_tree::current_record_matches(&wrong)?);
            }
            println!("{}", serde_json::to_string(&answers)?);
            Ok(0)
        }
        "leaf" => {
            fs::write(&args[1], std::process::id().to_string())?;
            if let Some(release) = args.get(2) {
                wait(Path::new(release))?;
            } else {
                thread::sleep(Duration::from_secs(30));
            }
            Ok(0)
        }
        "lease-leaf" => {
            let lock = DataLock::new(args[3].clone().into())?;
            let _held = lock.acquire(Duration::from_secs(2))?;
            fs::write(&args[1], std::process::id().to_string())?;
            wait(Path::new(&args[2]))?;
            Ok(0)
        }
        "plain-orphan" => {
            let root = Path::new(&args[1]);
            let mut child = Command::new(std::env::current_exe()?)
                .arg("lease-leaf")
                .arg(root.join("orphan-pid"))
                .arg(root.join("orphan-release"))
                .arg(root.join("orphan.lock"))
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()?;
            wait(&root.join("orphan-pid"))?;
            let _ = child.try_wait()?;
            Ok(0)
        }
        "membership" => {
            let claim = Path::new(&args[1])
                .join("sessions")
                .join(format!("{}.json", args[2]));
            wait(&claim)?;
            let record: serde_json::Value = serde_json::from_slice(&fs::read(&claim)?)?;
            let same_pid = record["pid"].as_u64() == Some(u64::from(std::process::id()));
            #[cfg(unix)]
            let member = {
                unsafe extern "C" {
                    fn getpgrp() -> i32;
                }
                // SAFETY: read-only scalar kernel identity, no pointers.
                record["tree"]["kind"] == "pgid"
                    && record["tree"]["group"].as_i64() == Some(i64::from(unsafe { getpgrp() }))
            };
            #[cfg(windows)]
            let member = {
                #[link(name = "kernel32")]
                unsafe extern "system" {
                    fn GetCurrentProcess() -> *mut std::ffi::c_void;
                    fn OpenJobObjectW(
                        access: u32,
                        inherit: i32,
                        name: *const u16,
                    ) -> *mut std::ffi::c_void;
                    fn IsProcessInJob(
                        process: *mut std::ffi::c_void,
                        job: *mut std::ffi::c_void,
                        result: *mut i32,
                    ) -> i32;
                    fn CloseHandle(handle: *mut std::ffi::c_void) -> i32;
                }
                let name = record["tree"]["group"].as_str().ok_or("job name absent")?;
                let wide = name.encode_utf16().chain(Some(0)).collect::<Vec<_>>();
                // SAFETY: trusted claim name is NUL terminated; the returned
                // query-only handle is closed on both success/error paths.
                let job = unsafe { OpenJobObjectW(4, 0, wide.as_ptr()) };
                if job.is_null() {
                    return Err(io::Error::last_os_error().into());
                }
                let mut member = 0;
                let ok = unsafe { IsProcessInJob(GetCurrentProcess(), job, &mut member) };
                let error = (ok == 0).then(io::Error::last_os_error);
                unsafe { CloseHandle(job) };
                if let Some(error) = error {
                    return Err(error.into());
                }
                member != 0
            };
            println!(
                "{}",
                serde_json::json!({"claim_preceded_observation":same_pid,"same_kernel_tree":member})
            );
            Ok(0)
        }
        "tree" => {
            let root = Path::new(&args[1]);
            let marker = root.join("descendant");
            let mut command = Command::new(std::env::current_exe()?);
            command.arg("leaf").arg(&marker);
            if args[2] == "release" {
                command.arg(root.join("release"));
            }
            let mut child = command.spawn()?;
            wait(&marker)?;
            fs::write(root.join("leader"), std::process::id().to_string())?;
            io::stdout().write_all(b"TAIL")?;
            io::stdout().flush()?;
            if args[2] == "hold" {
                thread::sleep(Duration::from_secs(30));
            } else {
                let _ = child.try_wait()?;
            }
            Ok(0)
        }
        "reported-tree" => {
            let root = Path::new(&args[1]);
            let marker = root.join("descendant");
            let mut command = Command::new(std::env::current_exe()?);
            command.arg("leaf").arg(&marker);
            if args[2] == "separate" {
                let child = OwnedTree::spawn(&mut command)?;
                let mut record = child.record();
                record["pidToken"] = record["token"].take();
                numera_core::storage::atomic::write_json(&root.join("descendant.json"), &record)?;
                // The caller must settle this separately owned, durably
                // reported tree. Ending it in fixture teardown would hide a
                // broken capture boundary.
                std::mem::forget(child);
            } else {
                let mut child = command.spawn()?;
                let token = numera_core::ownership::identity::started_at(child.id())?;
                numera_core::storage::atomic::write_json(
                    &root.join("descendant.json"),
                    &serde_json::json!({"pid":child.id(),"pidToken":token}),
                )?;
                let _ = child.try_wait()?;
            }
            wait(&marker)?;
            io::stdout().write_all(b"TAIL")?;
            io::stdout().flush()?;
            if args[3] == "hold" {
                thread::sleep(Duration::from_secs(30));
            }
            Ok(0)
        }
        "sleep" => {
            if let Some(marker) = args.get(1) {
                fs::write(marker, std::process::id().to_string())?;
            }
            thread::sleep(Duration::from_secs(30));
            Ok(0)
        }
        _ => unreachable!("guarded by dispatch"),
    }
}
