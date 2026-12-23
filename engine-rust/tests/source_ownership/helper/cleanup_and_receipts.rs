use crate::fd_and_adapter::capture_initialization_diagnostic;
use crate::*;

#[cfg(windows)]
pub(super) fn forced_cleanup_drop(root: &Path) -> Result<i32, Box<dyn std::error::Error>> {
    use numera_core::ownership::{
        capture, identity, recorded_tree,
        test_support::{Backend, with_backend},
    };
    struct Denied;
    impl Backend for Denied {
        fn signal(&self, _: i32, _: bool) -> Option<io::Result<()>> {
            Some(Err(io::Error::from_raw_os_error(5)))
        }
    }
    let mut command = Command::new(std::env::current_exe()?);
    command
        .arg("tree")
        .arg(root)
        .arg("exit")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut tree = OwnedTree::spawn(&mut command)?;
    wait(&root.join("leader"))?;
    tree.child_mut().wait()?;
    let mut record = tree.record();
    record["pidToken"] = record["token"].take();
    let leaf: u32 = fs::read_to_string(root.join("descendant"))?.parse()?;
    let token = identity::started_at(leaf)?;
    assert!(identity::alive(leaf, token)?);
    let diagnostic = tree.job_member_diagnostics()?;
    let members = diagnostic["members"]
        .as_array()
        .ok_or("Job members absent")?;
    let witnesses: Vec<_> = members
        .iter()
        .filter(|row| row["leader"] == false)
        .collect();
    assert!(witnesses.iter().all(|row| row["membership"] == "verified"));
    assert!(
        witnesses
            .iter()
            .any(|row| row["pid"] == leaf && row["wait"] == "live")
    );
    let before = descriptors()?;
    with_backend(std::sync::Arc::new(Denied), || drop(tree));
    let retained = descriptors()?;
    assert_eq!(
        retained,
        before + witnesses.len(),
        "Failed Drop must retain original Child/Job and every verified member witness"
    );
    assert!(identity::alive(leaf, token)?);
    assert!(!recorded_tree::empty(&record)?);
    let failures = capture::retry_retained(Duration::from_secs(1));
    assert!(
        failures.is_empty(),
        "Owned retry did not prove complete cleanup"
    );
    assert!(recorded_tree::empty(&record)?);
    assert!(!identity::alive(leaf, token)?);
    let after = descriptors()?;
    // Rust's Child retains both pi.hProcess and pi.hThread even after wait;
    // together with the original Job this owner costs exactly three handles.
    assert_eq!(
        after + 3,
        before,
        "Completed retry must close original Child process/thread, Job and every cleanup witness"
    );
    println!(
        "{}",
        serde_json::json!({"retained":true,"empty":true,"before":before,"after":after})
    );
    Ok(0)
}
pub(super) fn cancellation_error(root: &Path) -> Result<i32, Box<dyn std::error::Error>> {
    use numera_core::ownership::{
        test_support::{Backend, with_backend},
        unit_report,
    };
    use std::sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc,
    };
    struct Refuse {
        request: mpsc::Sender<()>,
        acquired: Mutex<mpsc::Receiver<()>>,
        reached: AtomicBool,
        code: i32,
    }
    impl Backend for Refuse {
        fn before_spawn(&self) -> Option<io::Result<()>> {
            self.reached.store(true, Ordering::SeqCst);
            Some((|| {
                self.request.send(()).map_err(io::Error::other)?;
                self.acquired
                    .lock()
                    .map_err(|_| io::Error::other("Receipt rendezvous poisoned"))?
                    .recv_timeout(Duration::from_secs(2))
                    .map_err(io::Error::other)?;
                Err(io::Error::from_raw_os_error(self.code))
            })())
        }
    }
    let receipt =
        std::env::var_os(unit_report::ENV).ok_or("Cancellation fixture receipt absent")?;
    let lock = DataLock::for_file(Path::new(&receipt))?;
    let (request, requested) = mpsc::channel();
    let (held, acquired) = mpsc::channel();
    let (release, released) = mpsc::channel();
    let holder = thread::spawn(move || -> io::Result<()> {
        requested
            .recv_timeout(Duration::from_secs(3))
            .map_err(io::Error::other)?;
        let _guard = lock.acquire(Duration::from_secs(1))?;
        held.send(()).map_err(io::Error::other)?;
        released
            .recv_timeout(Duration::from_secs(8))
            .map_err(io::Error::other)?;
        Ok(())
    });
    let code = if cfg!(windows) { 5 } else { 13 };
    let original = io::Error::from_raw_os_error(code);
    let hook = Arc::new(Refuse {
        request,
        acquired: Mutex::new(acquired),
        reached: AtomicBool::new(false),
        code,
    });
    let mut session = Session::admit(root, "p", "cancellation-fixture")?;
    let work = fs::read_dir(root.join(".updates/work"))?
        .next()
        .ok_or("Admission receipt absent")??
        .path();
    let before = fs::read(&work)?;
    let mut command = Command::new(std::env::current_exe()?);
    command
        .args(["emit", "unexpected", "0"])
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let started = Instant::now();
    let outcome = with_backend(hook.clone(), || {
        session
            .spawn(&mut command, "inert fixture")
            .map(|tree| tree.pid())
    });
    let elapsed = started.elapsed();
    release.send(())?;
    holder
        .join()
        .map_err(|_| "Receipt cancellation lock holder panicked")??;
    assert!(hook.reached.load(Ordering::SeqCst));
    let error = outcome.err().ok_or("Pre-birth failure was accepted")?;
    assert!(
        error.kind() == original.kind(),
        "Cancellation failure replaced the original OS error kind"
    );
    assert!(
        error.raw_os_error() == original.raw_os_error(),
        "Cancellation failure replaced the original raw OS error"
    );
    assert!(
        error.to_string() == original.to_string(),
        "Cancellation failure replaced the original error display"
    );
    assert!(
        elapsed < Duration::from_secs(7),
        "Failed receipt cancellation exceeded its existing five-second lock window"
    );
    drop(session);
    assert!(
        fs::read(&work)? == before,
        "Failed cancellation released or changed its admission receipt"
    );
    let report = unit_report::read(Path::new(&receipt))?;
    assert!(
        !report.complete,
        "Failed cancellation invented a completed receipt"
    );
    assert!(
        report.trees.is_empty(),
        "Pre-birth refusal invented a process tree"
    );
    assert!(matches!(
        numera_core::ownership::claims::read(root, "p"),
        numera_core::ownership::claims::Claim::Absent
    ));
    Ok(0)
}
#[cfg(unix)]
pub(super) fn uncertain_spawn(root: &Path) -> Result<i32, Box<dyn std::error::Error>> {
    use std::{
        ffi::CString,
        os::{
            fd::AsRawFd,
            unix::{ffi::OsStrExt, process::CommandExt},
        },
    };
    let marker = fs::File::create(root.join("forked-child"))?;
    let descriptor = marker.as_raw_fd();
    let mut command = Command::new(std::env::current_exe()?);
    command.stdout(Stdio::null()).stderr(Stdio::null());
    // SAFETY: the callback uses only async-signal-safe OS calls and stack data.
    // It deliberately leaves a real descendant, then reports ENOENT before exec.
    unsafe {
        command.pre_exec(move || {
            let descendant = libc::fork();
            if descendant < 0 {
                return Err(io::Error::last_os_error());
            }
            if descendant == 0 {
                libc::close(descriptor);
                loop {
                    libc::pause();
                }
            }
            let row = [libc::getpid(), descendant];
            if libc::write(descriptor, row.as_ptr().cast(), std::mem::size_of_val(&row))
                != std::mem::size_of_val(&row) as isize
            {
                libc::kill(descendant, libc::SIGKILL);
                libc::waitpid(descendant, std::ptr::null_mut(), 0);
                return Err(io::Error::last_os_error());
            }
            Err(io::Error::from_raw_os_error(libc::ENOENT))
        });
    }
    let outcome = OwnedTree::spawn(&mut command);
    let row = fs::read(root.join("forked-child"))?;
    let leader = i32::from_ne_bytes(row.get(..4).ok_or("Fork leader missing")?.try_into()?);
    let descendant = u32::try_from(i32::from_ne_bytes(
        row.get(4..8).ok_or("Fork descendant missing")?.try_into()?,
    ))?;
    let token = numera_core::ownership::identity::started_at(descendant)?
        .ok_or("Real fork descendant vanished")?;
    let alive = numera_core::ownership::identity::alive(descendant, Some(token))?;
    // SAFETY: this controlled paused descendant cannot exit/recycle itself;
    // its exact observed birth still matches immediately before termination.
    if alive && unsafe { libc::kill(i32::try_from(descendant)?, libc::SIGKILL) } != 0 {
        return Err(io::Error::last_os_error().into());
    }
    let tree = serde_json::json!({"tree":{"kind":"pgid","group":leader}});
    let end = Instant::now() + Duration::from_secs(2);
    while !numera_core::ownership::tree::record_empty(&tree)? {
        if Instant::now() >= end {
            return Err("Fork control tree did not settle".into());
        }
        thread::sleep(Duration::from_millis(5));
    }
    assert!(
        alive,
        "Post-fork failure control never had its real live descendant"
    );
    let error = outcome.err().ok_or("Post-fork ENOENT was accepted")?;
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
    assert_eq!(error.raw_os_error(), Some(libc::ENOENT));
    let path = std::env::var_os(numera_core::ownership::unit_report::ENV)
        .ok_or("Negative fixture receipt absent")?;
    let report = numera_core::ownership::unit_report::read(Path::new(&path))?;
    assert!(
        !report.complete,
        "Post-fork ENOENT resolved an uncertain spawn intent"
    );
    assert!(
        report.trees.is_empty(),
        "Failed generic spawn invented a tree identity"
    );

    // A generic factory can create its executable in pre_exec. Builtin worker
    // validation must never become an unconditional Command path preflight.
    let destination = root.join("callback-created-executable");
    let source = CString::new(std::env::current_exe()?.as_os_str().as_bytes())?;
    let target = CString::new(destination.as_os_str().as_bytes())?;
    let mut command = Command::new(&destination);
    command
        .args(["emit", "created", "0"])
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // SAFETY: stable NUL-terminated buffers and one async-signal-safe OS call.
    unsafe {
        command.pre_exec(move || {
            if libc::symlink(source.as_ptr(), target.as_ptr()) == 0 {
                Ok(())
            } else {
                Err(io::Error::last_os_error())
            }
        });
    }
    let mut owner = OwnedTree::spawn(&mut command)?;
    owner.settle(Duration::from_secs(2))?;
    assert!(destination.is_file());
    assert!(
        !numera_core::ownership::unit_report::read(Path::new(&path))?.complete,
        "A later successful spawn cancelled an unrelated uncertain attempt"
    );
    Ok(0)
}
pub(super) fn receipt_run(root: &Path, damage: &str) -> Result<i32, Box<dyn std::error::Error>> {
    use numera_core::ownership::{
        capture,
        capture_units::Units,
        identity, recorded_tree,
        test_support::{Backend, with_backend},
        unit_report,
    };
    use std::sync::Arc;
    let mut command = Command::new(std::env::current_exe()?);
    if damage == "create" {
        fs::write(root.join("jobs"), b"obstruct receipt directory")?;
        command.arg("sleep").arg(root.join("unexpected-child"));
        let refused = Units::new(root, &mut command).is_err();
        println!(
            "{}",
            serde_json::json!({"refused":refused,"spawned":root.join("unexpected-child").exists()})
        );
        return Ok(0);
    }
    if damage == "spawn" {
        command = Command::new(root.join("unavailable-native-command"));
    } else if damage == "remove" {
        command.args(["emit", "complete", "0"]);
    } else if damage == "leader" {
        command
            .arg("closed-writers")
            .arg(root.join("producer-born"));
    } else {
        command.arg("damage-nested").arg(root).arg(damage);
    }
    let mut units = Units::new(root, &mut command)?;
    let receipt = command
        .get_envs()
        .find_map(|(key, value)| {
            (key == unit_report::ENV)
                .then(|| value.map(std::path::PathBuf::from))
                .flatten()
        })
        .ok_or("receipt env absent")?;
    let _ = capture_initialization_diagnostic()?;
    #[cfg(windows)]
    if damage == "missing" {
        // FormatMessageW can initialize Windows message resources at the first
        // OS error formatting. Isolate this from the exact receipt/pipe count.
        let missing = io::Error::from_raw_os_error(2);
        let first = missing.to_string();
        let count = descriptors()?;
        assert_eq!(missing.to_string(), first);
        assert_eq!(descriptors()?, count);
    }
    let handles =
        windows_handle_diagnostics::Attribution::before(Instant::now() + Duration::from_secs(5));
    let before = descriptors()?;
    let begin = Instant::now();
    let limits = || capture::Limits {
        wall: Duration::from_millis(500),
        idle: Duration::from_millis(500),
        bytes: 65536,
        cleanup: Duration::from_millis(400),
    };
    struct Refused {
        root: std::path::PathBuf,
        leader: bool,
    }
    impl Backend for Refused {
        fn group_empty(&self, group: i32) -> Option<io::Result<bool>> {
            if self.leader {
                return Some(Ok(false));
            }
            fs::read(self.root.join("escaped.json"))
                .ok()
                .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
                .and_then(|record| {
                    (record["pid"].as_u64() == Some(group as u64)).then_some(Ok(false))
                })
        }
        fn signal(&self, target: i32, _: bool) -> Option<io::Result<()>> {
            if self.leader {
                return Some(Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "controlled producer cleanup refusal",
                )));
            }
            fs::read(self.root.join("escaped.json"))
                .ok()
                .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
                .and_then(|record| {
                    (record["pid"].as_i64() == Some(-i64::from(target))).then(|| {
                        Err(io::Error::new(
                            io::ErrorKind::PermissionDenied,
                            "controlled nested cleanup refusal",
                        ))
                    })
                })
        }
    }
    let answer = if damage == "tree" || damage == "leader" {
        with_backend(
            Arc::new(Refused {
                root: root.into(),
                leader: damage == "leader",
            }),
            || units.run(&mut command, limits(), || false),
        )
    } else if damage == "remove" {
        numera_core::vault::testing::with_observer(
            |event| {
                if event.operation == "before-capture-report-remove" {
                    Err(io::Error::new(
                        io::ErrorKind::PermissionDenied,
                        "controlled receipt removal refusal",
                    ))
                } else {
                    Ok(numera_core::vault::testing::Action::Continue)
                }
            },
            || units.run(&mut command, limits(), || false),
        )
    } else {
        units.run(&mut command, limits(), || false)
    };
    let elapsed = begin.elapsed();
    let failed = answer.is_err();
    let diagnostic = answer.as_ref().err().map(ToString::to_string);
    let pending = units.pending();
    let after = descriptors()?;
    let handle_attribution = handles.on_failure(damage != "leader" && before != after);
    let retained = answer
        .as_ref()
        .err()
        .and_then(|failure| failure.retained_record())
        .is_some();
    let producer_live = if damage == "leader" {
        let pid: u32 = fs::read_to_string(root.join("producer-born"))?.parse()?;
        identity::alive(pid, identity::started_at(pid)?)?
    } else {
        false
    };
    let receipt_exists = receipt.is_file();
    let before_retry_pending = units.pending();
    // Preserve acceptance observations before this explicit fixture retry.
    let mut answer = answer;
    if let Err(failure) = &mut answer {
        failure.settle(Duration::from_secs(1))?;
    }
    if let Ok(bytes) = fs::read(root.join("escaped.json")) {
        let record: serde_json::Value = serde_json::from_slice(&bytes)?;
        let _ = recorded_tree::settle(&record, Duration::from_secs(1));
    }
    if matches!(damage, "missing" | "malformed" | "utf8") {
        if receipt.exists() {
            fs::remove_file(&receipt)?;
        }
        unit_report::initialize(&receipt)?;
    }
    units.settle(Duration::from_secs(1))?;
    println!(
        "{}",
        serde_json::json!({"failed":failed,"diagnostic":diagnostic,"pending":pending,"retained_tree":retained,"producer_live":producer_live,"receipt_exists":receipt_exists,"before":before,"after":after,"elapsed_ms":elapsed.as_millis(),"before_retry_pending":before_retry_pending,"after_retry_pending":units.pending(),"handle_attribution":handle_attribution})
    );
    Ok(0)
}
