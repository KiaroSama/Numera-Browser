use crate::*;

pub(super) fn proved_dead_a_child_that_survives_the_kill_is_not_reported_as_stopped() -> TestResult
{
    use numera_core::ownership::test_support::{Backend, with_backend};
    use std::sync::atomic::{AtomicBool, Ordering};
    struct Fault {
        forced: AtomicBool,
        calls: std::sync::Mutex<Vec<bool>>,
        escalates: bool,
        refuses: bool,
    }
    impl Backend for Fault {
        fn group_empty(&self, _: i32) -> Option<io::Result<bool>> {
            Some(Ok(self.escalates && self.forced.load(Ordering::SeqCst)))
        }
        fn signal(&self, _: i32, force: bool) -> Option<io::Result<()>> {
            self.calls.lock().expect("signal log").push(force);
            if force {
                self.forced.store(true, Ordering::SeqCst);
            }
            Some(if self.refuses {
                Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "injected signal refusal",
                ))
            } else {
                Ok(())
            })
        }
    }
    let t = temp("prove-before-release")?;
    let mut tree = spawn_tree(t.path(), true)?;
    let record = as_record(&tree);
    let fault = Arc::new(Fault {
        forced: AtomicBool::new(false),
        calls: std::sync::Mutex::new(Vec::new()),
        escalates: false,
        refuses: false,
    });
    let result = with_backend(fault.clone(), || {
        recorded_tree::settle(&record, Duration::from_millis(40))
    });
    let calls = fault.calls.lock().expect("calls").clone();
    assert!(!result?);
    assert_eq!(
        calls,
        if cfg!(windows) {
            vec![true]
        } else {
            vec![false, true]
        }
    );
    assert!(
        !tree.empty()?,
        "fixture cleanup ran before acceptance observation"
    );
    tree.settle(Duration::from_secs(2))?;
    Ok(())
}

pub(super) fn proved_dead_a_signal_that_is_refused_is_not_reported_as_stopped() -> TestResult {
    use numera_core::ownership::test_support::{Backend, with_backend};
    use std::sync::atomic::{AtomicBool, Ordering};
    struct Fault {
        forced: AtomicBool,
        calls: std::sync::Mutex<Vec<bool>>,
        escalates: bool,
        refuses: bool,
    }
    impl Backend for Fault {
        fn group_empty(&self, _: i32) -> Option<io::Result<bool>> {
            Some(Ok(self.escalates && self.forced.load(Ordering::SeqCst)))
        }
        fn signal(&self, _: i32, force: bool) -> Option<io::Result<()>> {
            self.calls.lock().expect("signal log").push(force);
            if force {
                self.forced.store(true, Ordering::SeqCst);
            }
            Some(if self.refuses {
                Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "injected signal refusal",
                ))
            } else {
                Ok(())
            })
        }
    }
    let t = temp("prove-before-release")?;
    let mut tree = spawn_tree(t.path(), true)?;
    let record = as_record(&tree);
    let fault = Arc::new(Fault {
        forced: AtomicBool::new(false),
        calls: std::sync::Mutex::new(Vec::new()),
        escalates: false,
        refuses: true,
    });
    let result = with_backend(fault.clone(), || {
        recorded_tree::settle(&record, Duration::from_millis(40))
    });
    let calls = fault.calls.lock().expect("calls").clone();
    assert!(result.is_err());
    assert_eq!(
        calls,
        if cfg!(windows) {
            vec![true]
        } else {
            vec![false]
        }
    );
    assert!(
        !tree.empty()?,
        "fixture cleanup ran before acceptance observation"
    );
    tree.settle(Duration::from_secs(2))?;
    Ok(())
}

pub(super) fn proved_dead_a_job_that_ignores_the_first_signal_is_escalated() -> TestResult {
    use numera_core::ownership::test_support::{Backend, with_backend};
    use std::sync::atomic::{AtomicBool, Ordering};
    struct Fault {
        forced: AtomicBool,
        calls: std::sync::Mutex<Vec<bool>>,
        escalates: bool,
        refuses: bool,
    }
    impl Backend for Fault {
        fn group_empty(&self, _: i32) -> Option<io::Result<bool>> {
            Some(Ok(self.escalates && self.forced.load(Ordering::SeqCst)))
        }
        fn signal(&self, _: i32, force: bool) -> Option<io::Result<()>> {
            self.calls.lock().expect("signal log").push(force);
            if force {
                self.forced.store(true, Ordering::SeqCst);
            }
            Some(if self.refuses {
                Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "injected signal refusal",
                ))
            } else {
                Ok(())
            })
        }
    }
    let t = temp("prove-before-release")?;
    let mut tree = spawn_tree(t.path(), true)?;
    let record = as_record(&tree);
    let fault = Arc::new(Fault {
        forced: AtomicBool::new(false),
        calls: std::sync::Mutex::new(Vec::new()),
        escalates: true,
        refuses: false,
    });
    let result = with_backend(fault.clone(), || {
        recorded_tree::settle(&record, Duration::from_millis(40))
    });
    let calls = fault.calls.lock().expect("calls").clone();
    assert!(result?);
    assert_eq!(
        calls,
        if cfg!(windows) {
            vec![true]
        } else {
            vec![false, true]
        }
    );
    assert!(
        !tree.empty()?,
        "fixture cleanup ran before acceptance observation"
    );
    tree.settle(Duration::from_secs(2))?;
    Ok(())
}

pub(super) fn proved_dead_a_job_that_cannot_be_killed_is_not_recorded_as_stopped() -> TestResult {
    use numera_core::ownership::test_support::{Backend, with_backend};
    use std::sync::atomic::{AtomicBool, Ordering};
    struct Fault {
        forced: AtomicBool,
        calls: std::sync::Mutex<Vec<bool>>,
        escalates: bool,
        refuses: bool,
    }
    impl Backend for Fault {
        fn group_empty(&self, _: i32) -> Option<io::Result<bool>> {
            Some(Ok(self.escalates && self.forced.load(Ordering::SeqCst)))
        }
        fn signal(&self, _: i32, force: bool) -> Option<io::Result<()>> {
            self.calls.lock().expect("signal log").push(force);
            if force {
                self.forced.store(true, Ordering::SeqCst);
            }
            Some(if self.refuses {
                Err(io::Error::new(
                    io::ErrorKind::PermissionDenied,
                    "injected signal refusal",
                ))
            } else {
                Ok(())
            })
        }
    }
    let t = temp("prove-before-release")?;
    let mut tree = spawn_tree(t.path(), true)?;
    let record = as_record(&tree);
    let fault = Arc::new(Fault {
        forced: AtomicBool::new(false),
        calls: std::sync::Mutex::new(Vec::new()),
        escalates: false,
        refuses: true,
    });
    fs::create_dir_all(t.path().join("jobs"))?;
    let mut job = record.clone();
    job["id"] = "job".into();
    job["started"] = 1000.0.into();
    write_json(&t.path().join("jobs/job.json"), &job)?;
    let store = numera_core::jobs::JobStore::new(t.path().into());
    let result = with_backend(fault.clone(), || store.stop("job", "source-host", 1001.0));
    assert!(result.is_err());
    assert!(!t.path().join("jobs/job.exit").exists());
    let after = store.get("job", 1001.0)?.ok_or("job disappeared")?;
    assert_ne!(after["state"], "stopped");
    assert_eq!(after["running"], true);
    assert!(
        !tree.empty()?,
        "fixture cleanup ran before acceptance observation"
    );
    tree.settle(Duration::from_secs(2))?;
    Ok(())
}

pub(super) fn session_ownership_a_claim_that_cannot_be_read_refuses_every_destructive_operation()
-> TestResult {
    let t = temp("destructive-claim-guard")?;
    profile(t.path(), "p")?;
    let repo = numera_core::storage::repo::ProfileRepo::new(t.path().into(), None);
    let data = repo.user_data_path("p")?;
    fs::write(data.join("Cookies"), b"live")?;
    let archive = t.path().join("before.numera");
    repo.backup("p", &archive, "source-host")?
        .ok_or("backup absent")?;
    fs::create_dir_all(t.path().join("sessions"))?;
    fs::write(t.path().join("sessions/p.json"), b"{")?;
    assert!(repo.delete("p", "source-host", 1001.0).is_err());
    assert!(repo.delete_session("p", "source-host").is_err());
    assert!(
        repo.backup("p", &t.path().join("during.numera"), "source-host")
            .is_err()
    );
    assert!(
        repo.restore(&archive, false, "source-host", 1001.0)
            .is_err()
    );
    assert!(repo.get("p")?.is_some());
    assert_eq!(fs::read(data.join("Cookies"))?, b"live");
    Ok(())
}

pub(super) fn session_ownership_a_destructive_operation_refuses_our_own_standing_claim()
-> TestResult {
    let t = temp("destructive-claim-guard")?;
    profile(t.path(), "p")?;
    let repo = numera_core::storage::repo::ProfileRepo::new(t.path().into(), None);
    let data = repo.user_data_path("p")?;
    fs::write(data.join("Cookies"), b"live")?;
    let archive = t.path().join("before.numera");
    repo.backup("p", &archive, "source-host")?
        .ok_or("backup absent")?;
    let mut tree = spawn_tree(t.path(), true)?;
    claims::take(t.path(), "p", &tree, "source-host", "browser")?;
    assert!(repo.delete("p", "source-host", 1001.0).is_err());
    assert!(repo.delete_session("p", "source-host").is_err());
    assert!(
        repo.backup("p", &t.path().join("during.numera"), "source-host")
            .is_err()
    );
    assert!(
        repo.restore(&archive, false, "source-host", 1001.0)
            .is_err()
    );
    assert!(repo.get("p")?.is_some());
    assert_eq!(fs::read(data.join("Cookies"))?, b"live");
    tree.settle(Duration::from_secs(2))?;
    Ok(())
}

pub(super) fn session_ownership_the_public_session_delete_honours_the_durable_claim() -> TestResult
{
    let t = temp("destructive-claim-guard")?;
    profile(t.path(), "p")?;
    let repo = numera_core::storage::repo::ProfileRepo::new(t.path().into(), None);
    let data = repo.user_data_path("p")?;
    fs::write(data.join("Cookies"), b"live")?;
    let archive = t.path().join("before.numera");
    repo.backup("p", &archive, "source-host")?
        .ok_or("backup absent")?;
    let mut tree = spawn_tree(t.path(), true)?;
    claims::take(t.path(), "p", &tree, "source-host", "browser")?;
    assert!(repo.delete("p", "source-host", 1001.0).is_err());
    assert!(repo.delete_session("p", "source-host").is_err());
    assert!(
        repo.backup("p", &t.path().join("during.numera"), "source-host")
            .is_err()
    );
    assert!(
        repo.restore(&archive, false, "source-host", 1001.0)
            .is_err()
    );
    assert!(repo.get("p")?.is_some());
    assert_eq!(fs::read(data.join("Cookies"))?, b"live");
    tree.settle(Duration::from_secs(2))?;
    Ok(())
}
