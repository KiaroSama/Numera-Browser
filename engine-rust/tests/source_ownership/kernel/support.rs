use crate::*;

pub(super) fn inherited_transfer(case: &str, scenario: impl FnOnce() -> TestResult) -> TestResult {
    const CHILD: &str = "NUMERA_OWNERSHIP_TRANSFER_CASE";
    if std::env::var(CHILD).ok().as_deref() == Some(case) {
        return scenario();
    }
    let root = temp("inherited-spawn-transfer")?;
    let mut child = Command::new(std::env::current_exe()?);
    child
        .args(["--exact", case, "--test-threads=1"])
        .env(CHILD, case);
    let mut units = numera_core::ownership::capture_units::Units::new(root.path(), &mut child)?;
    let output = units
        .run(&mut child, limit(Duration::from_secs(45)), || false)
        .map_err(|error| {
            io::Error::other(format!(
                "Original transfer case left its inherited receipt incomplete: {error}"
            ))
        })?;
    let transcript = String::from_utf8_lossy(&output.stdout);
    let snapshot_unavailable = transcript.contains("Receipt counter snapshot unavailable");
    let assertion_line = transcript
        .split("panicked at tests/source_ownership/kernel.rs:")
        .nth(1)
        .and_then(|tail| tail.split(':').next())
        .and_then(|line| line.parse::<u32>().ok());
    assert_eq!(
        output.exit, 0,
        "Original nested transfer case failed (snapshot_unavailable={snapshot_unavailable}, assertion_line={assertion_line:?})"
    );
    assert!(
        !units.pending(),
        "Successful child retained its transfer receipt"
    );
    Ok(())
}
pub(super) fn selected_pending() -> Result<u64, Box<dyn std::error::Error>> {
    let path = std::env::var_os(unit_report::ENV).ok_or("Inherited receipt absent")?;
    let scope = std::env::var(unit_report::SCOPE_ENV)?;
    // Other producers legitimately append to this shared receipt. Counter
    // assertions need a consistent bounded read, rather than a try-lock poll.
    unit_report::diagnostic(Path::new(&path), Duration::from_secs(1), Some(&scope))
        .map_err(|error| io::Error::new(error.kind(), "Receipt counter snapshot unavailable"))?["pending_selected"]
        .as_u64()
        .ok_or_else(|| "Pending transfer count absent".into())
}
pub(super) fn contended_snapshot() -> Result<u64, Box<dyn std::error::Error>> {
    let path = std::env::var_os(unit_report::ENV).ok_or("Inherited receipt absent")?;
    let lock = DataLock::for_file(Path::new(&path))?;
    let (held, acquired) = mpsc::channel();
    let holder = thread::spawn(move || -> io::Result<()> {
        let _guard = lock.acquire(Duration::from_secs(1))?;
        held.send(()).map_err(io::Error::other)?;
        thread::sleep(Duration::from_millis(50));
        Ok(())
    });
    acquired.recv_timeout(Duration::from_secs(2))?;
    let snapshot = selected_pending();
    holder
        .join()
        .map_err(|_| "Receipt snapshot lock holder panicked")??;
    snapshot
}
pub(super) fn cancellation_error_preserves_os_cause() -> TestResult {
    let root = temp("failed-cancellation-os-cause")?;
    let receipt = receipt(root.path())?;
    let mut child = command("cancellation-error")?;
    child
        .arg(root.path())
        .env(unit_report::ENV, &receipt)
        .env(unit_report::SCOPE_ENV, "failed-cancellation-fixture");
    let output = capture::run(&mut child, limit(Duration::from_secs(10)))
        .map_err(|error| io::Error::other(error.to_string()))?;
    assert_eq!(
        output.exit, 0,
        "Held-lock cancellation replaced the original OS cause or released admission"
    );
    assert!(!unit_report::read(&receipt)?.complete);
    assert_eq!(
        unit_report::diagnostic(&receipt, Duration::from_secs(1), None)?["pending_total"],
        1
    );
    Ok(())
}
pub(super) fn unpublished_query_failure() -> TestResult {
    use numera_core::ownership::test_support::{Backend, with_backend};
    struct Missing {
        pid: std::sync::atomic::AtomicU32,
        queries: std::sync::atomic::AtomicUsize,
    }
    impl Backend for Missing {
        fn birth(&self, pid: u32) -> Option<io::Result<Option<u64>>> {
            self.pid.store(pid, std::sync::atomic::Ordering::SeqCst);
            Some(Ok(None))
        }
        fn group_empty(&self, group: i32) -> Option<io::Result<bool>> {
            (group as u32 == self.pid.load(std::sync::atomic::Ordering::SeqCst)).then(|| {
                self.queries
                    .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "controlled unpublished tree observation refusal",
                ))
            })
        }
        #[cfg(windows)]
        fn job_query(&self) -> Option<io::Result<()>> {
            self.queries
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Some(Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "controlled unpublished Job observation refusal",
            )))
        }
    }
    let before = selected_pending()?;
    let mut child = command("sleep")?;
    child.stdout(Stdio::null()).stderr(Stdio::null());
    let hook = Arc::new(Missing {
        pid: std::sync::atomic::AtomicU32::new(0),
        queries: std::sync::atomic::AtomicUsize::new(0),
    });
    assert!(with_backend(hook.clone(), || OwnedTree::spawn(&mut child)).is_err());
    let pid = hook.pid.load(std::sync::atomic::Ordering::SeqCst);
    assert!(pid > 0);
    assert!(
        !identity::alive(pid, None)?,
        "Failed birth observation retained a live direct child"
    );
    assert_eq!(
        selected_pending()?,
        before + 1,
        "Unknown kernel result resolved an intent"
    );
    let queries = hook.queries.load(std::sync::atomic::Ordering::SeqCst);
    assert!(!with_backend(hook.clone(), || capture::retry_retained(Duration::ZERO)).is_empty());
    assert_eq!(
        hook.queries.load(std::sync::atomic::Ordering::SeqCst),
        queries,
        "Expired cleanup performed another kernel observation"
    );
    assert!(!with_backend(hook, || capture::retry_retained(Duration::from_secs(1))).is_empty());
    assert_eq!(
        selected_pending()?,
        before + 1,
        "Repeated query failure resolved an intent"
    );
    let receipt = PathBuf::from(std::env::var_os(unit_report::ENV).ok_or("Receipt absent")?);
    let lock = DataLock::for_file(&receipt)?;
    let (held, acquired) = mpsc::channel();
    let (release, released) = mpsc::channel();
    let holder = thread::spawn(move || -> io::Result<()> {
        let _guard = lock.acquire(Duration::from_secs(1))?;
        held.send(()).map_err(io::Error::other)?;
        released.recv().map_err(io::Error::other)?;
        Ok(())
    });
    acquired.recv_timeout(Duration::from_secs(2))?;
    let started = Instant::now();
    let blocked = capture::retry_retained(Duration::from_millis(30));
    let elapsed = started.elapsed();
    release.send(())?;
    holder
        .join()
        .map_err(|_| "Receipt lock holder panicked")??;
    assert!(
        !blocked.is_empty(),
        "Contended cancellation receipt was treated as durable"
    );
    assert!(
        elapsed < Duration::from_secs(1),
        "Receipt cancellation extended the original cleanup deadline"
    );
    assert_eq!(selected_pending()?, before + 1);
    assert!(capture::retry_retained(Duration::from_secs(1)).is_empty());
    assert_eq!(
        selected_pending()?,
        before,
        "Proved-empty retry failed to resolve its original receipt"
    );
    Ok(())
}
#[cfg(unix)]
pub(super) fn unpublished_live_descendant() -> TestResult {
    use numera_core::ownership::test_support::{Backend, with_backend};
    struct Native;
    impl Backend for Native {}
    struct Missing {
        root: PathBuf,
        record: std::sync::Mutex<Option<Value>>,
    }
    impl Backend for Missing {
        fn birth(&self, pid: u32) -> Option<io::Result<Option<u64>>> {
            Some((|| {
                wait_file(&self.root.join("descendant"))?;
                let birth = with_backend(Arc::new(Native), || identity::started_at(pid))?
                    .ok_or_else(|| io::Error::other("Live fixture birth absent"))?;
                *self.record.lock().expect("fixture record") =
                    Some(json!({"pid":pid,"pidToken":birth,"tree":{"kind":"pgid","group":pid}}));
                Ok(None)
            })())
        }
    }
    let root = temp("unpublished-live-descendant")?;
    let before = selected_pending()?;
    let mut child = command("tree")?;
    child
        .arg(root.path())
        .arg("hold")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let hook = Arc::new(Missing {
        root: root.path().into(),
        record: std::sync::Mutex::new(None),
    });
    assert!(with_backend(hook.clone(), || OwnedTree::spawn(&mut child)).is_err());
    let record = hook
        .record
        .lock()
        .expect("fixture record")
        .clone()
        .ok_or("Live tree record absent")?;
    let leaf: u32 = fs::read_to_string(root.path().join("descendant"))?.parse()?;
    assert!(
        process_running(leaf, None)?,
        "Refusal fixture lost its actual live descendant"
    );
    assert!(!recorded_tree::empty(&record)?);
    assert_eq!(
        selected_pending()?,
        before + 1,
        "Live descendant resolved a spawn intent"
    );
    assert!(!capture::retry_retained(Duration::from_secs(1)).is_empty());
    assert_eq!(selected_pending()?, before + 1);
    assert!(
        process_running(leaf, None)?,
        "Unidentified PGID was used as signal authority"
    );
    assert!(recorded_tree::settle(&record, Duration::from_secs(2))?);
    assert!(recorded_tree::empty(&record)?);
    assert!(capture::retry_retained(Duration::from_secs(1)).is_empty());
    assert_eq!(selected_pending()?, before);
    Ok(())
}
#[cfg(unix)]
pub(super) fn uncertain_post_fork() -> TestResult {
    // Expected-uncertain protocol fixtures use their own receipt. It remains
    // physically pending after the real descendant has been independently
    // settled; no production cancellation or outer-scope suppression occurs.
    let root = temp("uncertain-post-fork")?;
    let receipt = receipt(root.path())?;
    let mut child = command("uncertain-spawn")?;
    child
        .arg(root.path())
        .env(unit_report::ENV, &receipt)
        .env(unit_report::SCOPE_ENV, "uncertain-fixture");
    let output = capture::run(&mut child, limit(Duration::from_secs(5)))
        .map_err(|error| io::Error::other(error.to_string()))?;
    assert_eq!(output.exit, 0, "Generic post-fork fixture failed");
    let report = unit_report::read(&receipt)?;
    assert!(
        !report.complete,
        "Generic post-fork failure was relabelled no-child"
    );
    assert_eq!(
        unit_report::diagnostic(&receipt, Duration::ZERO, None)?["pending_total"],
        1
    );
    for tree in &report.trees {
        assert!(recorded_tree::empty(tree)?);
    }
    Ok(())
}
pub(super) fn normalized(mut record: Value) -> Value {
    record["pidToken"] = record["token"].take();
    record
}
pub(super) fn now() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("clock")
        .as_secs_f64()
}
pub(super) struct Detached {
    pub(super) root: PathBuf,
    pub(super) id: String,
}
impl Drop for Detached {
    fn drop(&mut self) {
        let _ = numera_core::jobs::JobStore::new(self.root.clone()).stop(
            &self.id,
            "source-host",
            now(),
        );
    }
}
pub(super) fn legacy_refusal() -> TestResult {
    use numera_core::ownership::test_support::{Backend, with_backend};
    struct Signals(std::sync::atomic::AtomicUsize);
    impl Backend for Signals {
        fn signal(&self, _: i32, _: bool) -> Option<io::Result<()>> {
            self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Some(Err(io::Error::other("unexpected legacy signal")))
        }
    }
    let t = temp("legacy-no-identity")?;
    let path = t.path().join("jobs/old.json");
    write_json(
        &path,
        &json!({"id":"old","command":"launch","pid":std::process::id(),"pidToken":null,"started":0,"log":""}),
    )?;
    let before = fs::read(&path)?;
    let store = numera_core::jobs::JobStore::new(t.path().into());
    assert_eq!(
        store.get("old", now())?.ok_or("record missing")?["running"],
        true
    );
    let hook = Arc::new(Signals(std::sync::atomic::AtomicUsize::new(0)));
    let error = with_backend(hook.clone(), || store.stop("old", "source-host", now()))
        .expect_err("unverified legacy PID was stopped");
    assert!(error.to_string().contains("verified identity"));
    assert_eq!(hook.0.load(std::sync::atomic::Ordering::SeqCst), 0);
    assert_eq!(fs::read(path)?, before);
    assert!(!t.path().join("jobs/old.exit").exists());
    Ok(())
}
pub(super) struct AfterDescendant {
    pub(super) root: PathBuf,
    pub(super) record: Arc<std::sync::Mutex<Option<Value>>>,
}
impl numera_core::ownership::test_support::Backend for AfterDescendant {
    fn spawned(&self, record: &Value) -> Option<io::Result<()>> {
        *self.record.lock().expect("record") = Some(record.clone());
        Some((|| {
            wait_file(&self.root.join("descendant"))?;
            Err(io::Error::other("controlled durable record failure"))
        })())
    }
}
pub(super) fn claim_failure(descendant: bool) -> TestResult {
    use numera_core::vault::testing::{Action, with_observer};
    let t = temp("real-claim-publication-failure")?;
    let mut session = Session::admit(t.path(), "p", "source-host")?;
    let target = t.path().join("sessions/p.json");
    let root = t.path().to_owned();
    let seen = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let observed = seen.clone();
    let mut child = command(if descendant { "tree" } else { "sleep" })?;
    if descendant {
        child.arg(t.path()).arg("hold");
    } else {
        child.arg(t.path().join("born"));
    }
    child.stdout(Stdio::null()).stderr(Stdio::null());
    let error = with_observer(
        move |event| {
            if event.operation == "before-atomic-write" && event.path == target {
                wait_file(&root.join(if descendant { "descendant" } else { "born" }))?;
                observed.store(true, std::sync::atomic::Ordering::SeqCst);
                return Err(io::Error::other("controlled claim publication refusal"));
            }
            Ok(Action::Continue)
        },
        || session.spawn(&mut child, "browser").map(|tree| tree.pid()),
    )
    .expect_err("failed durable claim was accepted");
    assert!(
        error
            .to_string()
            .contains("controlled claim publication refusal")
    );
    assert!(
        seen.load(std::sync::atomic::Ordering::SeqCst),
        "publication hook was never reached"
    );
    let pid: u32 =
        fs::read_to_string(
            t.path()
                .join(if descendant { "descendant" } else { "born" }),
        )?
        .parse()?;
    assert!(!process_running(pid, None)?);
    assert!(session.tree_record().is_none());
    assert!(matches!(claims::read(t.path(), "p"), claims::Claim::Absent));
    Ok(())
}
#[cfg(windows)]
pub(super) fn windows_refusal(assign: bool) -> TestResult {
    use numera_core::ownership::test_support::{Backend, with_backend};
    struct Refuse {
        assign: bool,
        pid: std::sync::Mutex<Option<u32>>,
        creates: std::sync::atomic::AtomicUsize,
    }
    impl Backend for Refuse {
        fn job_create(&self) -> Option<io::Result<()>> {
            self.creates
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            (!self.assign).then(|| {
                Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "controlled Job creation refusal",
                ))
            })
        }
        fn job_assign(&self, pid: u32) -> Option<io::Result<()>> {
            *self.pid.lock().expect("pid") = Some(pid);
            Some(Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "controlled Job assignment refusal",
            )))
        }
    }
    let t = temp("windows-tree-refusal")?;
    let hook = Arc::new(Refuse {
        assign,
        pid: std::sync::Mutex::new(None),
        creates: std::sync::atomic::AtomicUsize::new(0),
    });
    let mut child = command("sleep")?;
    child
        .arg(t.path().join("unsafe-executed"))
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    assert!(with_backend(hook.clone(), || OwnedTree::spawn(&mut child)).is_err());
    assert_eq!(hook.creates.load(std::sync::atomic::Ordering::SeqCst), 1);
    let pid = *hook.pid.lock().expect("pid");
    if assign {
        assert!(!identity::alive(
            pid.ok_or("suspended child was not created")?,
            None
        )?);
    } else {
        assert!(pid.is_none());
    }
    assert!(
        !t.path().join("unsafe-executed").exists(),
        "unowned suspended child ran user code"
    );
    Ok(())
}
