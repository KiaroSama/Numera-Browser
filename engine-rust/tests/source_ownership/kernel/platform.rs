use super::support::*;
use crate::*;

#[cfg(unix)]
pub(super) fn owned_tree_a_group_of_corpses_is_not_a_running_browser() -> TestResult {
    let mut child = command("emit")?;
    child
        .args(["dead", "0"])
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut tree = OwnedTree::spawn(&mut child)?;
    tree.child_mut().wait()?;
    assert!(
        tree.empty()?,
        "an exited and reaped group was reported live"
    );
    tree.settle(Duration::from_secs(1))?;
    assert!(recorded_tree::empty(&as_record(&tree))?);
    Ok(())
}

pub(super) fn owned_tree_a_job_with_no_verified_identity_refuses_to_stop() -> TestResult {
    legacy_refusal()
}

pub(super) fn owned_tree_a_job_records_the_tree_beside_the_pid() -> TestResult {
    let t = temp("real-detached-job-tree")?;
    let store = numera_core::jobs::JobStore::new(t.path().into());
    let executable = fixture()?;
    let argv = vec![
        "sleep".into(),
        t.path().join("command-born").to_string_lossy().into_owned(),
    ];
    let record = store.spawn_detached(numera_core::jobs::SpawnOptions {
        executable: &executable,
        argv: &argv,
        command: "launch",
        profile: None,
        password: None,
    })?;
    let id = record["id"].as_str().ok_or("job id missing")?;
    let _owner = Detached {
        root: t.path().into(),
        id: id.into(),
    };
    wait_file(&t.path().join("command-born"))?;
    assert!(recorded_tree::verified(&record));
    assert!(matches!(
        record["tree"]["kind"].as_str(),
        Some("pgid" | "job")
    ));
    assert!(record["pidToken"].as_u64().is_some());
    assert_eq!(record["running"], true);
    let stopped = store
        .stop(id, "source-host", now())?
        .ok_or("stopped job absent")?;
    assert_eq!(stopped["running"], false);
    assert!(recorded_tree::empty(&record)?);
    Ok(())
}

pub(super) fn owned_tree_a_child_that_exits_before_it_can_be_named_records_its_outcome()
-> TestResult {
    let t = temp("real-detached-fast-failure")?;
    let store = numera_core::jobs::JobStore::new(t.path().into());
    let executable = fixture()?;
    let argv = vec!["emit".into(), "failed".into(), "3".into()];
    let record = store.spawn_detached(numera_core::jobs::SpawnOptions {
        executable: &executable,
        argv: &argv,
        command: "warmup",
        profile: None,
        password: None,
    })?;
    let id = record["id"].as_str().ok_or("job id absent")?;
    let _owner = Detached {
        root: t.path().into(),
        id: id.into(),
    };
    let end = Instant::now() + Duration::from_secs(5);
    let after = loop {
        let after = store.get(id, now())?.ok_or("job disappeared")?;
        if after["running"] == false {
            break after;
        }
        assert!(
            Instant::now() < end,
            "fast child outcome never became durable"
        );
        thread::sleep(Duration::from_millis(10));
    };
    let exit_path = t.path().join("jobs").join(format!("{id}.exit"));
    assert_eq!(
        after["state"],
        "failed",
        "detached supervisor outcome present: {}",
        exit_path.is_file()
    );
    assert_eq!(after["exit"], 3);
    assert!(exit_path.is_file());

    use numera_core::ownership::test_support::{Backend, with_backend};
    struct PublishOnSupervisorExit {
        root: PathBuf,
        supervisor: u32,
        birth: u64,
    }
    impl Backend for PublishOnSupervisorExit {
        fn alive(&self, pid: u32, token: Option<u64>) -> Option<io::Result<bool>> {
            (pid == self.supervisor).then(|| {
                assert_eq!(token, Some(self.birth));
                numera_core::jobs::JobStore::new(self.root.clone()).record_exit(
                    "outcome-race",
                    3,
                    now(),
                )?;
                Ok(false)
            })
        }
    }
    let race = temp("detached-outcome-publication")?;
    fs::create_dir(race.path().join("jobs"))?;
    let supervisor = std::process::id();
    let birth = identity::started_at(supervisor)?.ok_or("Supervisor birth missing")?;
    write_json(
        &race.path().join("jobs/outcome-race.json"),
        &json!({"id":"outcome-race", "pid":record["pid"], "pidToken":record["pidToken"],
                "started":now(), "supervisorPid":supervisor, "supervisorToken":birth}),
    )?;
    let observer = Arc::new(PublishOnSupervisorExit {
        root: race.path().into(),
        supervisor,
        birth,
    });
    let outcome = with_backend(observer, || {
        numera_core::jobs::JobStore::new(race.path().into()).get("outcome-race", now())
    })?
    .ok_or("Job disappeared during outcome publication")?;
    assert_eq!(outcome["state"], "failed");
    assert_eq!(outcome["exit"], 3);
    assert_eq!(outcome["running"], false);
    Ok(())
}

#[cfg(unix)]
pub(super) fn owned_tree_a_job_that_could_not_be_identified_refuses_to_stop() -> TestResult {
    inherited_transfer(
        "kernel::owned_tree_a_job_that_could_not_be_identified_refuses_to_stop",
        || {
            use numera_core::ownership::test_support::{Backend, with_backend};
            struct Missing(std::sync::Mutex<Option<u32>>);
            impl Backend for Missing {
                fn birth(&self, pid: u32) -> Option<io::Result<Option<u64>>> {
                    *self.0.lock().expect("pid") = Some(pid);
                    Some(Ok(None))
                }
            }
            let mut child = command("sleep")?;
            child.stdout(Stdio::null()).stderr(Stdio::null());
            let hook = Arc::new(Missing(std::sync::Mutex::new(None)));
            assert!(with_backend(hook.clone(), || OwnedTree::spawn(&mut child)).is_err());
            let pid = hook.0.lock().expect("pid").ok_or("child was never born")?;
            assert!(
                !identity::alive(pid, None)?,
                "native refusal left an unnamed child alive"
            );
            legacy_refusal()?;
            unpublished_live_descendant()?;
            uncertain_post_fork()?;
            super::signal_errors::controls()
        },
    )
}

pub(super) fn owned_tree_a_finished_job_that_left_something_running_is_not_called_finished()
-> TestResult {
    let t = temp("real-job-surviving-browser")?;
    let mut tree = spawn_tree(t.path(), false)?;
    tree.child_mut().wait()?;
    let mut record = as_record(&tree);
    record["id"] = "j1".into();
    record["command"] = "launch".into();
    record["started"] = 0.into();
    write_json(&t.path().join("jobs/j1.json"), &record)?;
    write_json(
        &t.path().join("jobs/j1.exit"),
        &json!({"state":"done","exit":0}),
    )?;
    let store = numera_core::jobs::JobStore::new(t.path().into());
    let after = store.get("j1", now())?.ok_or("job missing")?;
    assert_eq!(after["orphaned"], true);
    assert_eq!(after["running"], true);
    assert_eq!(
        store.prune(now())?,
        0,
        "a real surviving browser was pruned"
    );
    tree.settle(Duration::from_secs(1))?;
    assert_eq!(
        store.get("j1", now())?.ok_or("job missing")?["running"],
        false
    );
    Ok(())
}

#[cfg(windows)]
pub(super) fn owned_tree_every_kernel32_call_is_bound_and_the_library_is_one_object() -> TestResult
{
    use numera_core::ownership::test_support;
    let mut child = command("sleep")?;
    child.stdout(Stdio::null()).stderr(Stdio::null());
    let mut tree = OwnedTree::spawn(&mut child)?;
    let record = as_record(&tree);
    let token = record["pidToken"]
        .as_u64()
        .ok_or("Windows birth time absent")?;
    assert_eq!(identity::started_at(tree.pid())?, Some(token));
    assert!(identity::alive(tree.pid(), Some(token))?);
    assert!(!tree.empty()?);
    assert!(
        !tree.all_job_members_exited()?,
        "A live member must forbid accounting settlement"
    );
    let diagnostics = tree.job_member_diagnostics()?;
    assert_eq!(diagnostics["complete"], true);
    assert!(
        diagnostics["accounting"]["active_processes"]
            .as_u64()
            .is_some_and(|n| n > 0)
    );
    assert!(
        diagnostics["accounting"]["total_processes"]
            .as_u64()
            .is_some()
    );
    assert!(
        diagnostics["accounting"]["total_terminated_processes"]
            .as_u64()
            .is_some()
    );
    let rows = diagnostics["members"]
        .as_array()
        .ok_or("retained Job diagnostic rows absent")?;
    assert!(rows.len() <= 512);
    assert!(rows.iter().any(|row| row["pid"] == tree.pid()
        && row["leader"] == true
        && row["membership"] == "retained_leader"
        && row["wait"] == "live"));
    for row in rows {
        assert!(matches!(
            row["image_class"].as_str(),
            Some(
                "cargo"
                    | "cargo-fmt"
                    | "rustc"
                    | "rustfmt"
                    | "lld-link"
                    | "link"
                    | "mspdbsrv"
                    | "vctip"
                    | "conhost"
                    | "cmd"
                    | "powershell"
                    | "rustup"
                    | "node"
                    | "numera-engine"
                    | "numera-browser-runtime"
                    | "numera-xtask"
                    | "numera-native-candidate"
                    | "numera-http-observer"
                    | "unclassified"
            )
        ));
        if let Some(source) = row.get("image_source") {
            assert!(matches!(
                source.as_str(),
                Some(
                    "retained-process-handle"
                        | "process-snapshot"
                        | "process-snapshot-no-match"
                        | "unavailable"
                )
            ));
        }
        for key in ["image_error_code", "image_snapshot_error_code"] {
            if let Some(code) = row.get(key) {
                assert!(
                    code.is_null()
                        || code
                            .as_i64()
                            .is_some_and(|value| i32::try_from(value).is_ok()),
                    "Diagnostic image error code exceeded its numeric bound"
                );
            }
        }
        assert!(row.get("argv").is_none());
        assert!(row.get("path").is_none());
    }
    struct UncertainJob;
    impl test_support::Backend for UncertainJob {
        fn job_query(&self) -> Option<io::Result<()>> {
            Some(Err(io::Error::other("controlled Job query uncertainty")))
        }
    }
    assert!(
        test_support::with_backend(Arc::new(UncertainJob), || tree.all_job_members_exited())
            .is_err()
    );
    assert!(!recorded_tree::empty(&record)?);
    let _peak = tree.peak_job_memory()?;
    tree.settle(Duration::from_secs(2))?;
    assert!(tree.empty()?);
    assert!(tree.all_job_members_exited()?);
    let diagnostics = tree.job_member_diagnostics()?;
    assert_eq!(diagnostics["member_count"], 0);
    assert_eq!(diagnostics["accounting"]["active_processes"], 0);
    assert!(!identity::alive(tree.pid(), Some(token))?);
    assert!(recorded_tree::empty(&record)?);
    Ok(())
}

#[cfg(windows)]
pub(super) fn session_ownership_a_session_that_cannot_be_owned_is_not_spawned() -> TestResult {
    windows_refusal(false)
}

#[cfg(windows)]
pub(super) fn session_ownership_a_child_that_cannot_be_put_in_its_job_is_stopped() -> TestResult {
    windows_refusal(true)
}

#[cfg(windows)]
pub(super) fn session_tree_mandatory_a_driver_that_cannot_be_put_in_a_job_is_stopped() -> TestResult
{
    windows_refusal(true)
}

#[cfg(windows)]
pub(super) fn session_tree_mandatory_a_job_that_cannot_be_created_refuses_before_anything_starts()
-> TestResult {
    windows_refusal(false)
}

pub(super) fn proved_dead_a_child_that_dies_between_the_poll_and_the_signal_is_fine() -> TestResult
{
    use numera_core::ownership::test_support::{Backend, with_backend};
    struct Raced {
        release: PathBuf,
        record: Value,
        called: std::sync::atomic::AtomicBool,
    }
    impl Backend for Raced {
        fn signal(&self, _: i32, _: bool) -> Option<io::Result<()>> {
            self.called.store(true, std::sync::atomic::Ordering::SeqCst);
            fs::write(&self.release, b"go").expect("release");
            let end = Instant::now() + Duration::from_secs(2);
            while !recorded_tree::empty(&self.record).unwrap_or(false) {
                assert!(Instant::now() < end, "cooperative child never exited");
                thread::sleep(Duration::from_millis(5));
            }
            Some(Err(io::Error::from(io::ErrorKind::NotFound)))
        }
    }
    let t = temp("poll-signal-death-race")?;
    let ready = t.path().join("ready");
    let release = t.path().join("release");
    let mut child = command("ready")?;
    child
        .arg(&ready)
        .arg("ok")
        .arg(&release)
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut tree = OwnedTree::spawn(&mut child)?;
    wait_file(&ready)?;
    let hook = Arc::new(Raced {
        release,
        record: as_record(&tree),
        called: std::sync::atomic::AtomicBool::new(false),
    });
    let result = with_backend(hook.clone(), || tree.settle(Duration::from_secs(2)));
    assert!(hook.called.load(std::sync::atomic::Ordering::SeqCst));
    assert!(
        result.is_ok(),
        "a proved-dead signal race was mistaken for refusal: {result:?}"
    );
    assert!(tree.child_mut().try_wait()?.is_some());
    Ok(())
}
