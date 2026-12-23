use crate::*;

pub(super) fn adapter(root: &Path) -> Result<i32, Box<dyn std::error::Error>> {
    let mode = fs::read_to_string(root.join("adapter-mode")).unwrap_or_else(|_| "normal".into());
    let mut browser = None;
    for line in io::stdin().lock().lines() {
        let request: serde_json::Value = serde_json::from_str(&line?)?;
        let operation = request["operation"].as_str().ok_or("operation absent")?;
        let result = match operation {
            "hello" => {
                serde_json::json!({"backends":{"playwright":{"installed":true,"version":"native-fixture"},"patchright":{"installed":true,"version":"native-fixture"},"camoufox":{"installed":true,"version":"native-fixture"},"cloak":{"installed":true,"version":"native-fixture"}},"default_addons":[]})
            }
            "open" if mode.trim() == "fail-open" => {
                println!(
                    "{}",
                    serde_json::json!({"protocol":1,"id":request["id"],"ok":false,"error":{"kind":"sdk","type":"FixtureContextFailure"}})
                );
                io::stdout().flush()?;
                continue;
            }
            "open" => {
                let claims = fs::read_dir(root.join("sessions"))?
                    .filter_map(Result::ok)
                    .filter(|entry| entry.path().extension().is_some_and(|ext| ext == "json"))
                    .filter_map(|entry| fs::read(entry.path()).ok())
                    .filter_map(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
                    .collect::<Vec<_>>();
                fs::write(
                    root.join("claims-before-open.json"),
                    serde_json::to_vec(&claims)?,
                )?;
                let mut child = Command::new(std::env::current_exe()?)
                    .arg(if mode.trim() == "lock-browser" {
                        "lock-browser"
                    } else {
                        "leaf"
                    })
                    .arg(if mode.trim() == "lock-browser" {
                        root.to_owned()
                    } else {
                        root.join("browser-pid")
                    })
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .spawn()?;
                wait(&root.join("browser-pid"))?;
                fs::write(root.join("page-created"), b"page")?;
                fs::write(
                    root.join("private-env"),
                    serde_json::to_vec(
                        &serde_json::json!({"update_token":std::env::var_os("NUMERA_UPDATE_TOKEN").is_some(),"update_ticket":std::env::var_os("NUMERA_UPDATE_TICKET").is_some(),"update_activation":std::env::var_os("NUMERA_UPDATE_ACTIVATION").is_some()}),
                    )?,
                )?;
                let _ = child.try_wait()?;
                browser = Some(child);
                serde_json::json!({"opened":true,"backend":request["backend"]})
            }
            "navigate" => serde_json::json!({"navigated":true}),
            "route" => serde_json::json!({"routed":true}),
            "mouse" => serde_json::json!({"performed":true}),
            "evaluate" => {
                serde_json::json!({"evaluated":true,"value":fs::read(root.join("evaluation.json")).ok().and_then(|bytes|serde_json::from_slice::<serde_json::Value>(&bytes).ok())})
            }
            "inspect" => {
                serde_json::json!({"url":"about:blank","user_agent":"native-fixture-agent"})
            }
            "cookies-read" => serde_json::json!({"cookies":[]}),
            "cookies-clear" => serde_json::json!({"cleared":true}),
            "cookies-add" => serde_json::json!({"added":true}),
            "close" => {
                if mode.trim() != "fail-close" {
                    if let Some(mut child) = browser.take() {
                        let _ = child.kill();
                        let _ = child.wait();
                    }
                }
                serde_json::json!({"closing":mode.trim()!="fail-close"})
            }
            _ => return Err(io::Error::other("Unknown native fixture operation").into()),
        };
        println!(
            "{}",
            serde_json::json!({"protocol":1,"id":request["id"],"ok":true,"result":result})
        );
        io::stdout().flush()?;
        if operation == "close" {
            return Ok(0);
        }
    }
    if let Some(mut child) = browser {
        let _ = child.kill();
        let _ = child.wait();
    }
    Ok(0)
}
pub(super) fn capture_initialization_diagnostic() -> io::Result<serde_json::Value> {
    #[cfg(windows)]
    {
        // Prepare the Windows standard-library paths outside the measurement.
        // The independent stdio control is repeated to prove the baseline is
        // stable before any product capture or fault injection runs.
        let cold = descriptors()?;
        let mut entropy = [0u8; 16];
        getrandom::fill(&mut entropy).map_err(io::Error::other)?;
        let rng_first = descriptors()?;
        getrandom::fill(&mut entropy).map_err(io::Error::other)?;
        let rng_second = descriptors()?;
        let mut pipe_closed = Vec::new();
        for _ in 0..2 {
            // Rust's child_pipe.rs caches a NamedPipe filesystem handle.
            let mut child = Command::new(std::env::current_exe()?)
                .args(["emit", "warm", "0"])
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()?;
            let status = match child.wait() {
                Ok(status) => status,
                Err(error) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return Err(error);
                }
            };
            drop(child);
            if !status.success() {
                return Err(io::Error::other(
                    "Independent stdio diagnostic fixture failed",
                ));
            }
            pipe_closed.push(descriptors()?);
        }
        if pipe_closed[0] != pipe_closed[1] {
            return Err(io::Error::other(
                "Independent stdio control did not stabilize",
            ));
        }
        Ok(
            serde_json::json!({"cold":cold,"rng_first":rng_first,"rng_second":rng_second,"stdio_closed":pipe_closed}),
        )
    }
    #[cfg(not(windows))]
    {
        Ok(serde_json::Value::Null)
    }
}
pub(super) fn fd_capture(timeout: bool) -> Result<i32, Box<dyn std::error::Error>> {
    let initialization = capture_initialization_diagnostic()?;
    let handles =
        windows_handle_diagnostics::Attribution::before(Instant::now() + Duration::from_secs(5));
    let before = descriptors()?;
    #[cfg(target_os = "linux")]
    let threads_before = fs::read_dir("/proc/self/task")?.count();
    let mut child = Command::new(std::env::current_exe()?);
    if timeout {
        child.arg("sleep");
    } else {
        child.args(["emit", "done", "0"]);
    }
    let budget = if timeout {
        Duration::from_millis(500)
    } else {
        Duration::from_secs(3)
    };
    let result = numera_core::ownership::capture::run(
        &mut child,
        numera_core::ownership::capture::Limits {
            wall: budget,
            idle: budget,
            bytes: 65536,
            cleanup: Duration::from_secs(2),
        },
    );
    let timed_out = result
        .as_ref()
        .err()
        .is_some_and(|error| error.kind() == io::ErrorKind::TimedOut);
    if !timeout {
        assert_eq!(result?.stdout, b"done");
    }
    let after = descriptors()?;
    #[cfg(target_os = "linux")]
    let threads_unchanged = Some(fs::read_dir("/proc/self/task")?.count() == threads_before);
    #[cfg(not(target_os = "linux"))]
    let threads_unchanged: Option<bool> = None;
    let handle_attribution = handles.on_failure(before != after);
    let handle_attribution_control: serde_json::Value =
        serde_json::from_str(&windows_handle_diagnostics::portable_controls())?;
    println!(
        "{}",
        serde_json::json!({"before":before,"after":after,"timed_out":timed_out,"threads_unchanged":threads_unchanged,"initialization":initialization,"handle_attribution":handle_attribution,"handle_attribution_control":handle_attribution_control})
    );
    Ok(0)
}
pub(super) fn fd_failure(marker: &Path) -> Result<i32, Box<dyn std::error::Error>> {
    use numera_core::ownership::{
        capture, identity,
        test_support::{Backend, with_backend},
    };
    use std::sync::{Arc, Mutex};
    let initialization = capture_initialization_diagnostic()?;
    let diagnostic_deadline = Instant::now() + Duration::from_secs(5);
    // Establish the OS handle cost of an owned, uncaptured child separately.
    let mut control = Command::new(std::env::current_exe()?);
    control
        .arg("sleep")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    {
        let mut warm = OwnedTree::spawn(&mut control)?;
        warm.settle(Duration::from_secs(2))?;
    }
    let handles = windows_handle_diagnostics::Attribution::before(diagnostic_deadline);
    let baseline = descriptors()?;
    let owner_extra = {
        let mut tree = OwnedTree::spawn(&mut control)?;
        let extra = descriptors()?.saturating_sub(baseline);
        tree.settle(Duration::from_secs(2))?;
        extra
    };
    let before = descriptors()?;
    struct Refused {
        marker: std::path::PathBuf,
        record: Mutex<Option<serde_json::Value>>,
    }
    impl Backend for Refused {
        fn spawned(&self, record: &serde_json::Value) -> Option<io::Result<()>> {
            *self.record.lock().expect("born record") = Some(record.clone());
            let mut record = record.clone();
            record["pidToken"] = record["token"].take();
            Some(numera_core::storage::atomic::write_json(
                &self.marker,
                &record,
            ))
        }
        fn group_empty(&self, _: i32) -> Option<io::Result<bool>> {
            Some(Ok(false))
        }
        fn signal(&self, _: i32, _: bool) -> Option<io::Result<()>> {
            Some(Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "controlled cleanup refusal",
            )))
        }
    }
    let observer = Arc::new(Refused {
        marker: marker.into(),
        record: Mutex::new(None),
    });
    let mut child = Command::new(std::env::current_exe()?);
    child.arg("sleep");
    let begin = Instant::now();
    let mut failure = with_backend(observer.clone(), || {
        capture::run(
            &mut child,
            capture::Limits {
                wall: Duration::from_millis(150),
                idle: Duration::from_millis(150),
                bytes: 65536,
                cleanup: Duration::from_millis(100),
            },
        )
    })
    .err()
    .ok_or("cleanup refusal was returned as success")?;
    let record = observer
        .record
        .lock()
        .expect("record")
        .clone()
        .ok_or("child was not started")?;
    let pid = record["pid"].as_u64().ok_or("pid absent")? as u32;
    let writer_live = identity::alive(pid, record["token"].as_u64())?;
    let retained = failure.retained_record().is_some();
    #[cfg(windows)]
    let witnesses = failure.retained_cleanup_witness_count();
    #[cfg(not(windows))]
    let witnesses = 0;
    let before_cleanup = descriptors()?;
    let elapsed = begin.elapsed();
    let handle_attribution_before_cleanup =
        handles.on_failure(before_cleanup != before + owner_extra + witnesses);
    failure.settle(Duration::from_secs(2))?;
    drop(failure);
    let after_cleanup = descriptors()?;
    let handle_attribution = handles.on_failure(after_cleanup != before);
    println!(
        "{}",
        serde_json::json!({"before":before,"owner_extra":owner_extra,"witnesses":witnesses,"before_cleanup":before_cleanup,"after_cleanup":after_cleanup,"writer_live":writer_live,"retained":retained,"elapsed_ms":elapsed.as_millis(),"initialization":initialization,"handle_attribution":handle_attribution,"handle_attribution_before_cleanup":handle_attribution_before_cleanup})
    );
    Ok(0)
}
pub(super) fn fd_pipe_failure(stage: &str) -> Result<i32, Box<dyn std::error::Error>> {
    use numera_core::ownership::{
        capture, identity,
        test_support::{Backend, with_backend},
    };
    use std::sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    };
    struct Fault {
        stage: String,
        born: Mutex<Option<serde_json::Value>>,
        prepared: AtomicUsize,
        reads: AtomicUsize,
    }
    impl Backend for Fault {
        fn spawned(&self, record: &serde_json::Value) -> Option<io::Result<()>> {
            *self.born.lock().expect("born") = Some(record.clone());
            (self.stage == "spawned")
                .then(|| Err(io::Error::other("controlled spawned ownership failure")))
        }
        fn pipe_prepared(&self, index: usize) -> Option<io::Result<()>> {
            self.prepared.fetch_add(1, Ordering::SeqCst);
            (self.stage == "prepare" && index == 1).then(|| {
                Err(io::Error::other(
                    "controlled second pipe preparation failure",
                ))
            })
        }
        fn pipe_read(&self, index: usize) -> Option<io::Result<()>> {
            self.reads.fetch_add(1, Ordering::SeqCst);
            (self.stage == "read" && index == 1)
                .then(|| Err(io::Error::other("controlled stderr read failure")))
        }
    }
    let initialization = capture_initialization_diagnostic()?;
    let handles =
        windows_handle_diagnostics::Attribution::before(Instant::now() + Duration::from_secs(5));
    let before = descriptors()?;
    let fault = Arc::new(Fault {
        stage: stage.into(),
        born: Mutex::new(None),
        prepared: AtomicUsize::new(0),
        reads: AtomicUsize::new(0),
    });
    let mut child = Command::new(std::env::current_exe()?);
    child.arg("sleep");
    let begin = Instant::now();
    let mut failure = with_backend(fault.clone(), || {
        capture::run(
            &mut child,
            capture::Limits {
                wall: Duration::from_secs(3),
                idle: Duration::from_secs(3),
                bytes: 65536,
                cleanup: Duration::from_secs(1),
            },
        )
    })
    .err()
    .ok_or("pipe failure was accepted")?;
    let first = failure.to_string();
    let kind = failure.kind();
    for _ in 0..3 {
        failure.settle(Duration::from_millis(20))?;
        assert_eq!(failure.to_string(), first);
        assert_eq!(failure.kind(), kind);
    }
    let record = fault
        .born
        .lock()
        .expect("born")
        .clone()
        .ok_or("no actual child")?;
    let pid = record["pid"].as_u64().ok_or("no PID")? as u32;
    let child_live = identity::alive(pid, record["token"].as_u64())?;
    let after = descriptors()?;
    let elapsed = begin.elapsed();
    let handle_attribution = handles.on_failure(before != after);
    println!(
        "{}",
        serde_json::json!({"before":before,"after":after,"child_live":child_live,"error":first,"prepared":fault.prepared.load(Ordering::SeqCst),"reads":fault.reads.load(Ordering::SeqCst),"elapsed_ms":elapsed.as_millis(),"initialization":initialization,"handle_attribution":handle_attribution})
    );
    Ok(0)
}
