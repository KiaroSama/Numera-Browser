use super::*;

pub(super) fn fixed_adapter_probe_calls_preserve_sdk_args_and_refuse_invalid_deadlines()
-> Result<(), Box<dyn std::error::Error>> {
    let temporary = common::TempDirectory::new("adapter-probes")?;
    let root = temporary.path();
    for (index, invalid) in [
        serde_json::json!(0),
        serde_json::json!(true),
        serde_json::json!(45001),
        serde_json::json!("20"),
        serde_json::Value::Null,
    ]
    .into_iter()
    .enumerate()
    {
        let observed = root.join("driver/seen.json");
        let mut command = fixture::worker(root, "playwright", "probe")?;
        let mut sdk = Adapter::spawn(
            root,
            "a",
            "fixture-host",
            &mut command,
            Duration::from_secs(5),
        )?;
        let result = (|| -> Result<(), Box<dyn std::error::Error>> {
            sdk.open(
                "playwright",
                Map::from_iter([(
                    "user_data_dir".into(),
                    serde_json::json!(root.join("profile")),
                )]),
                Vec::new(),
                Duration::from_secs(5),
            )?;
            if index == 0 {
                assert_eq!(sdk.call("route", serde_json::json!({"pattern":"**/*","status":200,"content_type":"text/html","body":"<title>fixture</title>"}).as_object().cloned().ok_or("Route missing")?,Duration::from_secs(5))?["routed"],true);
                for (url, timeout, expected) in [
                    ("https://ok.fixture.test/", 20000, true),
                    ("https://failure.fixture.test/", 30000, false),
                    ("https://warmup.fixture.test/", 45000, true),
                ] {
                    let result = sdk.call(
                        "navigate",
                        serde_json::json!({"url":url,"timeout_ms":timeout,"tolerate_failure":true})
                            .as_object()
                            .cloned()
                            .ok_or("Navigation missing")?,
                        Duration::from_secs(5),
                    )?;
                    assert_eq!(result["navigated"], expected);
                }
                for (fields, expected) in [
                    (serde_json::json!({"action":"wheel","x":0,"y":200}), true),
                    (
                        serde_json::json!({"action":"move","x":50,"y":80,"steps":5}),
                        true,
                    ),
                    (serde_json::json!({"action":"wheel","x":0,"y":-1}), false),
                ] {
                    assert_eq!(
                        sdk.call(
                            "mouse",
                            fields.as_object().cloned().ok_or("Mouse fields missing")?,
                            Duration::from_secs(5)
                        )?["performed"],
                        expected
                    );
                }
                for (expression, expected) in [("success", true), ("fail", false)] {
                    let result = sdk.call("evaluate", serde_json::json!({"expression":expression,"argument":{"n":8},"tolerate_failure":true}).as_object().cloned().ok_or("Evaluation missing")?, Duration::from_secs(5))?;
                    assert_eq!(result["evaluated"], expected);
                    assert_eq!(
                        result["value"],
                        if expected {
                            serde_json::json!({"argument":{"n":8}})
                        } else {
                            serde_json::Value::Null
                        }
                    );
                }
            }
            assert!(sdk.call("navigate", serde_json::json!({"url":"https://ok.fixture.test/","new_page":true,"timeout_ms":invalid,"tolerate_failure":true}).as_object().cloned().ok_or("Invalid navigation missing")?, Duration::from_secs(5)).is_err());
            Ok(())
        })();
        sdk.finish(Duration::from_secs(5))?;
        drop(sdk);
        result?;
        let seen: serde_json::Value = serde_json::from_slice(&std::fs::read(observed)?)?;
        let seen = seen.as_array().ok_or("SDK observations missing")?;
        assert!(!seen.iter().any(|row| row["operation"] == "new_page"));
        assert_eq!(
            seen.last().ok_or("SDK close missing")?["operation"],
            "close"
        );
        if index == 0 {
            assert_eq!(seen[0]["pattern"], "**/*");
            assert_eq!(
                seen[1],
                serde_json::json!({"operation":"fulfill","status":200,"content_type":"text/html","body":"<title>fixture</title>"})
            );
            assert_eq!(seen[2]["timeout"], 20000, "Unexpected SDK calls: {seen:?}");
            assert_eq!(seen[2]["wait_until"], "domcontentloaded");
            assert_eq!(seen[4]["timeout"], 45000);
            assert_eq!(
                seen[5],
                serde_json::json!({"operation":"wheel","x":0,"y":200})
            );
            assert_eq!(
                seen[6],
                serde_json::json!({"operation":"move","x":50,"y":80,"steps":5})
            );
            assert_eq!(seen.len(), 11);
        } else {
            assert_eq!(seen.len(), 1, "Invalid deadline reached the SDK");
        }
        assert!(matches!(claims::read(root, "a"), claims::Claim::Absent));
    }
    let mut command = fixture::worker(root, "playwright", "probe")?;
    let mut sdk = Adapter::spawn(
        root,
        "a",
        "fixture-host",
        &mut command,
        Duration::from_secs(5),
    )?;
    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        sdk.open(
            "playwright",
            Map::from_iter([(
                "user_data_dir".into(),
                serde_json::json!(root.join("profile")),
            )]),
            Vec::new(),
            Duration::from_secs(5),
        )?;
        assert!(
            sdk.call(
                "evaluate",
                serde_json::json!({"expression":"nonfinite","tolerate_failure":true})
                    .as_object()
                    .cloned()
                    .ok_or("Evaluation missing")?,
                Duration::from_secs(5)
            )
            .is_err(),
            "Serialization failure was swallowed as an SDK failure"
        );
        Ok(())
    })();
    sdk.finish(Duration::from_secs(5))?;
    // RuntimeLog deliberately omits Windows FILE_SHARE_DELETE. Close the
    // completed adapter's log owner before deleting its fixture directory.
    drop(sdk);
    result?;
    assert!(matches!(claims::read(root, "a"), claims::Claim::Absent));
    for entry in std::fs::read_dir(root.join("logs"))? {
        assert!(!std::fs::read_to_string(entry?.path())?.contains("Sensitive SDK detail"));
    }
    temporary.cleanup()?;
    Ok(())
}

pub(super) fn fixed_input_preserves_empty_partial_coalesced_and_bounded_frames()
-> Result<(), Box<dyn std::error::Error>> {
    use std::io::Write;
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc,
    };
    struct Cancel(Arc<AtomicBool>);
    impl Drop for Cancel {
        fn drop(&mut self) {
            self.0.store(true, Ordering::Release);
        }
    }
    for (case_index, (chunks, invalid)) in [
        (vec![], false),
        (vec![b"{".to_vec()], true),
        (vec![b"{}".to_vec()], true),
        (vec![b"{".to_vec(), b"}\n{}\n".to_vec()], false),
        (vec![b"{}\n".to_vec()], false),
        (vec![vec![b'x'; 17]], true),
        (vec![b"[]\n".to_vec()], true),
        (vec![b"\xff\n".to_vec()], true),
    ]
    .into_iter()
    .enumerate()
    {
        let temporary = common::TempDirectory::new("fixed-native-input")?;
        let root = temporary.path();
        let ready = root.join("ready");
        let partial = root.join("partial");
        let mut command = fixture::command(
            root,
            "frames",
            json!({"chunks":chunks,"ready":ready,"partial":partial}),
        )?;
        command
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped());
        let mut tree = numera_core::ownership::tree::OwnedTree::spawn(&mut command)?;
        let mut input = tree.child_mut().stdin.take().ok_or("Input pipe missing")?;
        let output = tree
            .child_mut()
            .stdout
            .take()
            .ok_or("Output pipe missing")?;
        let cancelled = Arc::new(AtomicBool::new(false));
        let (send, recv) = mpsc::sync_channel(1);
        let result = std::thread::scope(|scope| -> Result<(), Box<dyn std::error::Error>> {
            let _cancel = Cancel(cancelled.clone());
            let worker = scope.spawn(move || {
                let stream = numera_core::native_input::Input::new(output, cancelled);
                let mut reader = std::io::BufReader::new(stream);
                let result = (|| -> std::io::Result<Vec<Value>> {
                    let mut values = Vec::new();
                    for _ in 0..8 {
                        match numera_core::browser::adapter::frame_with_limit(&mut reader, 16)? {
                            Some(value) => values.push(value),
                            None => return Ok(values),
                        }
                    }
                    Err(std::io::Error::other("Frame reader did not reach EOF"))
                })();
                let _ = send.send(result);
            });
            wait_fixture(&ready)?;
            assert!(
                matches!(recv.try_recv(), Err(mpsc::TryRecvError::Empty)),
                "Empty input was treated as EOF"
            );
            input.write_all(b"x")?;
            input.flush()?;
            if chunks.len() == 2 {
                wait_fixture(&partial)?;
                assert!(
                    matches!(recv.try_recv(), Err(mpsc::TryRecvError::Empty)),
                    "Partial frame was returned early"
                );
                input.write_all(b"y")?;
                input.flush()?;
            }
            let values = recv.recv_timeout(Duration::from_secs(5))?;
            worker.join().map_err(|_| "Input reader panicked")?;
            match values {
                Err(_) => assert!(invalid),
                Ok(values) => {
                    assert!(!invalid);
                    assert_eq!(
                        values,
                        if chunks.len() == 2 {
                            vec![json!({}), json!({})]
                        } else if chunks.is_empty() {
                            vec![]
                        } else {
                            vec![json!({})]
                        }
                    );
                }
            }
            Ok(())
        });
        drop(input);
        settle_input_fixture(&mut tree, case_index)?;
        result?;
        temporary.cleanup()?;
    }
    Ok(())
}

fn settle_input_fixture(
    tree: &mut numera_core::ownership::tree::OwnedTree,
    case_index: usize,
) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        use numera_core::ownership::{observation, test_support};
        use std::sync::{
            Arc, Mutex,
            atomic::{AtomicUsize, Ordering},
        };
        #[derive(Default)]
        struct Samples {
            rows: std::collections::VecDeque<Value>,
            omitted: usize,
        }
        #[derive(Default)]
        struct Probe {
            births: AtomicUsize,
            signals: AtomicUsize,
            groups: AtomicUsize,
            last: AtomicUsize,
            expected_pid: u32,
            expected_token: Option<u64>,
            samples: Mutex<Samples>,
        }
        impl test_support::Backend for Probe {
            fn macos_observed(&self, sample: &test_support::MacosObservation) {
                use test_support::MacosObservation;
                let sample = match sample {
                    MacosObservation::Birth { pid, token, error } => json!({
                        "kind":"birth", "pid":pid,
                        "branch":if error.is_some() { "error" } else if token.is_some() { "present" } else { "absent" },
                        "expected_pid":*pid == self.expected_pid,
                        "expected_token_present":self.expected_token.is_some(),
                        "token_matches":token.map(|token| Some(token) == self.expected_token),
                        "error_kind":error.map(|(kind,_)| format!("{kind:?}")),
                        "errno":error.and_then(|(_,errno)| errno),
                    }),
                    MacosObservation::Process {
                        requested_pid,
                        returned_bytes,
                        errno,
                        fields_complete,
                        fields,
                    } => json!({
                        "kind":"bsd", "requested_pid":requested_pid,
                        "returned_bytes":returned_bytes, "errno":errno,
                        "fields_complete":fields_complete, "pid":fields.pid,
                        "ppid":fields.parent, "pgid":fields.group,
                        "status":fields.status, "flags":fields.flags,
                        "in_exit":fields.in_exit,
                        "uids_uid_ruid_svuid":fields.uids,
                        "gids_gid_rgid_svgid":fields.gids,
                        "exit_status":fields.exit_status,
                        "birth_seconds":fields.birth_seconds,
                        "birth_micros":fields.birth_micros,
                    }),
                    MacosObservation::Group {
                        group,
                        capacity,
                        returned_bytes,
                        errno,
                        sampled_pids,
                        omitted_pids,
                        incomplete_sample,
                    } => json!({
                        "kind":"group", "group":group, "capacity":capacity,
                        "returned_bytes":returned_bytes, "errno":errno,
                        "sampled_pids":sampled_pids, "omitted_pids":omitted_pids,
                        "incomplete_sample":incomplete_sample,
                        "bsd_fields_only_for_existing_queries":true,
                    }),
                };
                let Ok(mut samples) = self.samples.lock() else {
                    return;
                };
                if samples.rows.len() == 32 {
                    samples.rows.pop_front();
                    samples.omitted += 1;
                }
                samples.rows.push_back(json!({
                    "boundary_code":self.last.load(Ordering::Relaxed), "sample":sample
                }));
            }
            fn birth(&self, _pid: u32) -> Option<std::io::Result<Option<u64>>> {
                self.births.fetch_add(1, Ordering::Relaxed);
                self.last.store(1, Ordering::Relaxed);
                None
            }
            fn signal(&self, _target: i32, _force: bool) -> Option<std::io::Result<()>> {
                self.signals.fetch_add(1, Ordering::Relaxed);
                self.last.store(2, Ordering::Relaxed);
                None
            }
            fn group_empty(&self, _group: i32) -> Option<std::io::Result<bool>> {
                self.groups.fetch_add(1, Ordering::Relaxed);
                self.last.store(3, Ordering::Relaxed);
                None
            }
        }
        let probe = Arc::new(Probe {
            expected_pid: tree.pid(),
            expected_token: tree.record()["token"].as_u64(),
            ..Probe::default()
        });
        let start = Instant::now();
        let result =
            test_support::with_backend(probe.clone(), || tree.settle(Duration::from_secs(5)));
        if let Err(error) = &result {
            let signals = probe.signals.load(Ordering::Relaxed);
            eprintln!(
                "Input fixture teardown case={case_index} elapsed_ms={} birth_calls={} signal_calls={signals} group_calls={} last_boundary_code={} errno={:?} kind={:?} {}",
                start.elapsed().as_millis(),
                probe.births.load(Ordering::Relaxed),
                probe.groups.load(Ordering::Relaxed),
                probe.last.load(Ordering::Relaxed),
                error.raw_os_error(),
                error.kind(),
                observation::diagnostic(
                    i32::try_from(tree.pid()).unwrap_or(0),
                    false,
                    signals > 0,
                    false
                )
            );
            if let Ok(samples) = probe.samples.lock() {
                eprintln!(
                    "Input fixture macOS passive samples case={case_index} rows={} omitted_events={} incomplete_event_history={} no_extra_queries=true enumerated_pids_may_be_unqueried=true samples={}",
                    samples.rows.len(),
                    samples.omitted,
                    samples.omitted != 0,
                    json!(samples.rows)
                );
            }
        }
        result
    }
    #[cfg(not(unix))]
    {
        let _ = case_index;
        tree.settle(Duration::from_secs(5))
    }
}

pub(super) fn native_transport_refuses_wrong_envelope_partial_frame_and_unresponsive_writer()
-> Result<(), Box<dyn std::error::Error>> {
    for mode in ["wrong-envelope", "partial-frame", "wait"] {
        let temporary = common::TempDirectory::new("browser-adapter-refusal")?;
        let mut command = fixture::command(temporary.path(), mode, json!({}))?;
        let result = Adapter::spawn(
            temporary.path(),
            "a",
            "fixture-host",
            &mut command,
            Duration::from_millis(250),
        );
        assert!(result.is_err());
        assert!(matches!(
            claims::read(temporary.path(), "a"),
            claims::Claim::Absent
        ));
        temporary.cleanup()?;
    }
    for (mode, has_reply) in [
        ("leader-exit-held-pipe", false),
        ("final-reply-held-pipe", true),
    ] {
        let temporary = common::TempDirectory::new("browser-adapter-leader-exit")?;
        let root = temporary.path();
        let mut command = fixture::command(root, mode, json!({"root":root}))?;
        let mut adapter = Adapter::spawn(
            root,
            "a",
            "fixture-host",
            &mut command,
            Duration::from_secs(3),
        )?;
        let record = match claims::read(root, "a") {
            claims::Claim::Record(record) => record,
            _ => return Err("Admitted adapter claim absent".into()),
        };
        let started = Instant::now();
        let response = adapter.call("navigate", Map::new(), Duration::from_secs(3));
        let elapsed = started.elapsed();
        if has_reply {
            assert_eq!(response?["navigated"], true);
        } else {
            assert_eq!(
                response
                    .expect_err("An exited producer supplied a reply")
                    .kind(),
                std::io::ErrorKind::UnexpectedEof
            );
        }
        let leaf: u32 = std::fs::read_to_string(root.join("held-pipe-child"))?.parse()?;
        assert!(core::ownership::identity::started_at(leaf)?.is_some());
        assert!(!core::ownership::tree::record_empty(&record)?);
        assert_eq!(
            claims::state(&claims::read(root, "a"), "fixture-host"),
            claims::State::Busy
        );
        let record = worker_claim::capture(record)?;
        adapter.finish(Duration::from_secs(3))?;
        assert!(core::ownership::tree::record_empty(&record)?);
        assert!(matches!(claims::read(root, "a"), claims::Claim::Absent));
        drop(adapter);
        temporary.cleanup()?;
        assert!(
            elapsed < Duration::from_secs(1),
            "A dead producer or accepted final reply was hidden until the RPC deadline"
        );
    }
    Ok(())
}

fn wait_fixture(path: &Path) -> std::io::Result<()> {
    let end = Instant::now() + Duration::from_secs(5);
    while !path.exists() {
        if Instant::now() >= end {
            return Err(std::io::Error::other("Fixture marker timed out"));
        }
        std::thread::park_timeout(Duration::from_millis(2));
    }
    Ok(())
}
