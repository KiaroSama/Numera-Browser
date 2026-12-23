use super::support::*;
use crate::*;

pub(super) fn helper_lifecycle_a_timed_out_helper_is_reaped() -> TestResult {
    let mut child = command("sleep")?;
    let mut born = None;
    let failure = capture::run_observed(
        &mut child,
        limit(Duration::from_millis(90)),
        || false,
        |event, _| {
            if let capture::Observation::Spawned { record } = event {
                born = Some(record);
            }
        },
    )
    .err()
    .expect("timeout returned output");
    assert_eq!(failure.kind(), io::ErrorKind::TimedOut);
    let born = born.ok_or("child never started")?;
    let pid = born["pid"].as_u64().ok_or("pid absent")? as u32;
    assert!(
        !identity::alive(pid, born["token"].as_u64())?,
        "killed helper was not reaped"
    );
    assert!(recorded_tree::empty(&normalized(born))?);
    Ok(())
}

pub(super) fn helper_lifecycle_an_unexpected_exception_still_ends_the_helper() -> TestResult {
    let t = temp("panic-capture-worker")?;
    let mut child = command("panic-capture")?;
    child.arg(t.path());
    let output = capture::run(&mut child, limit(Duration::from_secs(4)))?;
    assert_eq!(
        output.exit,
        0,
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let value: Value = serde_json::from_slice(&output.stdout)?;
    assert_eq!(value["panicked"], true);
    handle_attribution_evidence(&value);
    assert_eq!(value["child_gone"], true);
    assert_eq!(value["tree_empty"], true);
    assert_eq!(
        value["before"], value["after"],
        "unwinding leaked local pipe handles"
    );
    Ok(())
}

pub(super) fn helper_ownership_a_reader_that_cannot_reach_the_end_says_so() -> TestResult {
    let mut child = command("partial-writer")?;
    let mut stdout = Vec::new();
    let mut stderr = Vec::new();
    let failure = capture::run_observed_streamed(
        &mut child,
        limit(Duration::from_millis(140)),
        || false,
        |_, _| {},
        |index, chunk| {
            if index == 0 {
                stdout.extend_from_slice(chunk)
            } else {
                stderr.extend_from_slice(chunk)
            }
        },
    )
    .err()
    .expect("a live open writer was reported complete");
    assert_eq!(stdout, b"PARTIAL");
    assert!(stderr.is_empty());
    assert_eq!(failure.kind(), io::ErrorKind::TimedOut);
    assert!(failure.to_string().contains("stdout_eof=false"));
    Ok(())
}

pub(super) fn helper_terminal_state_a_clean_exit_with_failed_cleanup_is_not_a_result() -> TestResult
{
    use numera_core::ownership::test_support::{Backend, with_backend};
    struct Unknown;
    impl Backend for Unknown {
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
    let mut child = command("emit")?;
    child.args(["zero", "0"]);
    let mut failure = with_backend(Arc::new(Unknown), || {
        capture::run(&mut child, limit(Duration::from_secs(2)))
    })
    .err()
    .expect("clean leader exit escaped unproved tree cleanup");
    assert!(
        failure.retained_record().is_some(),
        "unproved cleanup discarded its owner"
    );
    let cause = failure.to_string();
    assert!(cause.contains("cleanup"));
    failure.settle(Duration::from_secs(1))?;
    assert!(failure.retained_record().is_none());
    assert_eq!(failure.to_string(), cause);
    Ok(())
}

pub(super) fn helper_lifecycle_matrix_failed_report_after_a_descendant_exists_ends_the_whole_tree()
-> TestResult {
    let t = temp("post-descendant-report-failure")?;
    let mut child = command("tree")?;
    child
        .arg(t.path())
        .arg("hold")
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let seen = Arc::new(std::sync::Mutex::new(None));
    let hook = AfterDescendant {
        root: t.path().to_owned(),
        record: seen.clone(),
    };
    let error = numera_core::ownership::test_support::with_backend(Arc::new(hook), || {
        OwnedTree::spawn(&mut child)
    })
    .err()
    .ok_or("record failure was accepted")?;
    assert!(
        error
            .to_string()
            .contains("controlled durable record failure")
    );
    let record = seen
        .lock()
        .expect("record")
        .clone()
        .ok_or("capture callback was not reached")?;
    assert!(recorded_tree::empty(&normalized(record.clone()))?);
    assert!(!identity::alive(
        record["pid"].as_u64().ok_or("pid")? as u32,
        record["token"].as_u64()
    )?);
    let descendant: u32 = fs::read_to_string(t.path().join("descendant"))?.parse()?;
    assert!(!process_running(descendant, None)?);
    Ok(())
}

pub(super) fn helper_lifecycle_matrix_failed_claim_callback_ends_the_captured_tree() -> TestResult {
    claim_failure(true)
}

pub(super) fn session_tree_mandatory_a_claim_that_cannot_be_narrowed_stops_the_driver() -> TestResult
{
    claim_failure(false)
}

pub(super) fn session_tree_mandatory_a_session_may_not_open_a_browser_it_cannot_own() -> TestResult
{
    inherited_transfer(
        "kernel::session_tree_mandatory_a_session_may_not_open_a_browser_it_cannot_own",
        || {
            let t = temp("refused-unnamed-session")?;
            let profile = profile(t.path(), "p")?;
            let session = Session::admit(t.path(), "p", "source-host")?;
            let adapter = t.path().join(if cfg!(windows) {
                "missing-sdk-driver.exe"
            } else {
                "missing-sdk-driver"
            });
            let expected = fs::metadata(&adapter)
                .err()
                .ok_or("Missing SDK fixture exists")?;
            assert_eq!(expected.kind(), io::ErrorKind::NotFound);
            let runtime = numera_core::browser::runtime::Runtime {
                adapter,
                cwd: t.path().into(),
                home: t.path().into(),
                logs: t.path().join("logs"),
                country: None,
                relay: None,
                binary_options: Default::default(),
                deployment: None,
                registry: None,
            };
            let error = runtime
                .open(session, profile, true, 1000.0)
                .err()
                .ok_or("unnamed driver accepted")?;
            assert_eq!(error.kind, "failed");
            assert_eq!(
                error.message,
                expected.to_string(),
                "Builtin preparation lost the actual NotFound cause"
            );
            assert!(matches!(claims::read(t.path(), "p"), claims::Claim::Absent));
            let _lease = SessionLease::acquire(&SessionLease::path_for(t.path(), "p")?)?;
            assert_eq!(
                contended_snapshot()?,
                0,
                "No-child builtin refusal created a spawn intent"
            );
            Ok(())
        },
    )
}

pub(super) fn session_tree_mandatory_a_driver_that_started_in_no_tree_is_stopped() -> TestResult {
    inherited_transfer(
        "kernel::session_tree_mandatory_a_driver_that_started_in_no_tree_is_stopped",
        || {
            use numera_core::ownership::test_support::{Backend, with_backend};
            struct Missing(std::sync::Mutex<Option<u32>>);
            impl Backend for Missing {
                fn birth(&self, pid: u32) -> Option<io::Result<Option<u64>>> {
                    *self.0.lock().expect("pid") = Some(pid);
                    Some(Ok(None))
                }
            }
            let t = temp("unnamed-born-driver")?;
            let mut session = Session::admit(t.path(), "p", "source-host")?;
            let missing = Arc::new(Missing(std::sync::Mutex::new(None)));
            let mut child = command("sleep")?;
            child.stdout(Stdio::null()).stderr(Stdio::null());
            assert!(
                with_backend(missing.clone(), || session.spawn(&mut child, "browser")).is_err()
            );
            let pid = missing
                .0
                .lock()
                .expect("pid")
                .ok_or("real child was never identified")?;
            assert!(!identity::alive(pid, None)?);
            assert!(session.tree_record().is_none());
            assert!(matches!(claims::read(t.path(), "p"), claims::Claim::Absent));
            assert_eq!(
                selected_pending()?,
                0,
                "Proved-empty child left a pending transfer"
            );
            drop(session);
            assert!(
                fs::read_dir(t.path().join(".updates/work"))?
                    .next()
                    .is_none(),
                "Proved-empty failed spawn retained its update admission receipt"
            );
            unpublished_query_failure()?;
            cancellation_error_preserves_os_cause()
        },
    )
}

pub(super) fn session_ownership_a_job_that_cannot_be_queried_is_not_empty() -> TestResult {
    use numera_core::ownership::test_support::{Backend, with_backend};
    struct Unknown(std::sync::atomic::AtomicUsize);
    impl Backend for Unknown {
        fn group_empty(&self, _: i32) -> Option<io::Result<bool>> {
            self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Some(Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "controlled kernel query refusal",
            )))
        }
        fn job_query(&self) -> Option<io::Result<()>> {
            self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Some(Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "controlled job query refusal",
            )))
        }
    }
    let mut child = command("sleep")?;
    child.stdout(Stdio::null()).stderr(Stdio::null());
    let mut tree = OwnedTree::spawn(&mut child)?;
    let hook = Arc::new(Unknown(std::sync::atomic::AtomicUsize::new(0)));
    assert!(
        with_backend(hook.clone(), || tree.empty()).is_err(),
        "query failure was read as empty"
    );
    assert_eq!(hook.0.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert!(identity::alive(
        tree.pid(),
        tree.record()["token"].as_u64()
    )?);
    assert!(!tree.empty()?);
    tree.settle(Duration::from_secs(1))?;
    assert!(tree.empty()?);
    Ok(())
}
