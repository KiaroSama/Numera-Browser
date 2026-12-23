use super::*;

pub(super) fn proof(platform: &str, failure: bool, invalid: bool) -> TestResult {
    let tmp = Temp::new("compiler-proof")?;
    let source = tmp.write("engine-rust/src/models.rs", b"fixed")?;
    let old = b"previous defect";
    let case = history::Case {
        target: "model_parity".into(),
        test: "fixture_named_assertion".into(),
        symptom: "fixture required assertion".into(),
        commit: "a".repeat(40),
        files: BTreeMap::from([("engine-rust/src/models.rs".into(), ci::sha(old))]),
        companions: BTreeMap::new(),
        platform: None,
    };
    let mut inputs = BTreeMap::from([(
        (
            case.commit.clone(),
            "engine-rust/src/models.rs".into(),
            ci::sha(old),
        ),
        old.to_vec(),
    )]);
    let mut calls = Vec::new();
    let original: Box<dyn std::error::Error + Send + Sync> = Box::new(io::Error::new(
        io::ErrorKind::TimedOut,
        "original proof failure",
    ));
    let address = (&*original) as *const dyn std::error::Error as *const ();
    let mut original = Some(original);
    let mut cleanup_calls = 0;
    let result = history::prove_cases_with_cleanup(
        &tmp.0,
        std::slice::from_ref(&case),
        platform,
        &mut inputs,
        |compile, case, command| {
            assert_eq!(fs::read(&source)?, old);
            let argv = command
                .get_args()
                .map(|a| a.to_string_lossy().into_owned())
                .collect::<Vec<_>>();
            calls.push(if compile { "cold" } else { "proof" });
            assert_eq!(
                argv.contains(&"--message-format=json".into()),
                !compile && platform == "win32"
            );
            if !compile {
                let limits = history::proof_limits(false);
                assert_eq!(limits.wall, Duration::from_secs(180));
                assert_eq!(limits.idle, Duration::from_secs(90));
                assert_eq!(
                    &argv[argv.len() - 4..],
                    [
                        case.test.clone(),
                        "--exact".into(),
                        "--test-threads=1".into(),
                        "--color=never".into()
                    ]
                );
                if failure {
                    return Err(original.take().expect("original once"));
                }
            }
            let stdout = if compile || invalid {
                Vec::new()
            } else {
                failed_transcript(&case.test, &case.symptom).into_bytes()
            };
            let mut stderr = Vec::new();
            if !compile && !invalid && platform == "win32" {
                let cargo = b"error: test failed, to rerun pass `--test model_parity`\n";
                for line in stdout.split_inclusive(|byte| *byte == b'\n') {
                    if line.starts_with(b"test result:") {
                        phase::observe_current(1, cargo);
                        stderr.extend_from_slice(cargo);
                    }
                    phase::observe_current(0, line);
                }
            }
            Ok(ci::owned::Output {
                command: capture::Output {
                    exit: if compile { 0 } else { 101 },
                    stdout,
                    stderr,
                },
                memory: Value::Null,
            })
        },
        |_| {
            cleanup_calls += 1;
            if invalid {
                Err(phase::CacheError::new("os"))
            } else {
                Ok(0)
            }
        },
    );
    assert_eq!(calls, ["cold", "proof"]);
    assert_eq!(fs::read(&source)?, b"fixed");
    assert!(!phase::active());
    assert_eq!(cleanup_calls, if platform == "win32" { 2 } else { 0 });
    if failure {
        let error = result.expect_err("original proof error");
        assert_eq!(
            (&*error) as *const dyn std::error::Error as *const (),
            address
        );
    } else if invalid {
        assert!(
            result
                .expect_err("invalid semantic proof")
                .to_string()
                .contains("Historical native regression did not fail")
        );
    } else {
        result?;
    }
    if platform == "linux" && !failure && !invalid {
        fixture_bridge_controls()?;
        let metadata = history::Registry::read()?
            .cases()?
            .into_iter()
            .find(|row| row.target == "native_environment")
            .ok_or("Metadata historical case missing")?;
        let path = "engine-rust/src/native_environment.rs";
        let old = history::case_sources(&metadata)?
            .remove(path)
            .ok_or("Metadata source missing")?;
        let fixed = fs::read(root().join(path))?;
        let replacement = ci::history_compat::replacement(&metadata, path, &old, &fixed)?
            .ok_or("Metadata semantic adaptation missing")?;
        assert_eq!(
            replacement.receipt["mode"],
            "native-equivalent-semantic-mutation"
        );
        assert_eq!(replacement.receipt["literal_historical_execution"], false);
        assert_eq!(
            replacement.receipt["current_before_sha256"],
            ci::sha(&fixed)
        );
        assert_eq!(
            replacement.receipt["mutated_after_sha256"],
            ci::sha(&replacement.bytes)
        );
        assert!(String::from_utf8_lossy(&replacement.bytes).contains(".numera-metadata-cache"));
        let mut unreviewed = metadata.clone();
        unreviewed.commit = "b".repeat(40);
        assert!(ci::history_compat::replacement(&unreviewed, path, &old, &fixed).is_err());
        assert!(
            ci::history_compat::replacement(
                &metadata,
                path,
                &old,
                b"different native source shape"
            )
            .is_err()
        );
        let synthetic = "q".repeat(1000);
        let refused = history::prove_cases_with(
            &tmp.0,
            std::slice::from_ref(&case),
            platform,
            &mut inputs,
            |compile, _, _| {
                assert!(
                    compile,
                    "A compiler failure must prevent semantic execution"
                );
                Ok(ci::owned::Output {
                    command: capture::Output {
                        exit: 101,
                        stdout: Vec::new(),
                        stderr: format!("error: independent native dependency is unavailable offline\ntoken={synthetic}\n").into_bytes(),
                    },
                    memory: Value::Null,
                })
            },
        );
        assert!(
            refused
                .expect_err("Compilation must precede semantic proof")
                .to_string()
                .contains("Historical source must compile")
        );
        let path = tmp.0.join("build/history").join(format!(
            "compile-{}.stderr.log",
            ci::sha(format!("{}:{}", case.target, case.test).as_bytes())
        ));
        let diagnostic = fs::read_to_string(path)?;
        assert!(diagnostic.contains("independent native dependency"));
        assert!(diagnostic.contains("[REDACTED]"));
        assert!(!diagnostic.contains(&synthetic));
        assert_eq!(fs::read(&source)?, b"fixed");
    }
    if invalid {
        let poisoned = history::prove_cases_with(
            &tmp.0,
            std::slice::from_ref(&case),
            "win32",
            &mut inputs,
            |compile, case, _| {
                let stdout = if compile {
                    Vec::new()
                } else {
                    format!(
                        "{}\n{}",
                        json!({"reason":"compiler-message","message":{"rendered":case.symptom}}),
                        failed_transcript(&case.test, "different production assertion")
                    )
                    .into_bytes()
                };
                Ok(ci::owned::Output {
                    command: capture::Output {
                        exit: if compile { 0 } else { 101 },
                        stdout,
                        stderr: Vec::new(),
                    },
                    memory: Value::Null,
                })
            },
        );
        assert!(
            poisoned
                .expect_err(
                    "compiler diagnostics must not manufacture the required runtime assertion"
                )
                .to_string()
                .contains("Historical native regression did not fail")
        );
        // A warmed target can fail while compiling another selected snapshot.
        // Keep that compiler error reviewable without counting it as semantic RED.
        let secret = "r".repeat(1000);
        let abi_failure = history::prove_cases_with(
            &tmp.0,
            std::slice::from_ref(&case),
            "linux",
            &mut inputs,
            |compile, _, _| {
                Ok(ci::owned::Output {
                    command: capture::Output {
                        exit: if compile { 0 } else { 101 },
                        stdout: Vec::new(),
                        stderr: if compile {
                            Vec::new()
                        } else {
                            format!("error[E0603]: historical caller ABI is private\npassword={secret}\n").into_bytes()
                        },
                    },
                    memory: Value::Null,
                })
            },
        );
        assert!(
            abi_failure
                .expect_err("A compiler exit must not count as the named assertion")
                .to_string()
                .contains("Historical native regression did not fail")
        );
        let retained = tmp.0.join("build/history").join(format!(
            "proof-{}.stderr.log",
            ci::sha(format!("{}:{}", case.target, case.test).as_bytes())
        ));
        let diagnostic = fs::read_to_string(retained)?;
        assert!(diagnostic.contains("error[E0603]: historical caller ABI is private"));
        assert!(diagnostic.contains("[REDACTED]"));
        assert!(!diagnostic.contains(&secret));
        assert_eq!(fs::read(&source)?, b"fixed");
        let (cache, diagnostic, _) = fixture(&tmp.0)?;
        let unwind = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            history::prove_cases_with(
                &tmp.0,
                std::slice::from_ref(&case),
                "win32",
                &mut inputs,
                |compile, _, _| {
                    if compile {
                        return Ok(ci::owned::Output {
                            command: capture::Output {
                                exit: 0,
                                stdout: Vec::new(),
                                stderr: Vec::new(),
                            },
                            memory: Value::Null,
                        });
                    }
                    // Only the post-proof pass can remove this newly emitted record.
                    let _ = fixture(&tmp.0)?;
                    panic!("controlled native proof unwind");
                },
            )
        }));
        assert!(unwind.is_err());
        assert_eq!(fs::read(&cache)?, diagnostic);
        assert_eq!(fs::read(tmp.0.join("engine-rust/src/models.rs"))?, b"fixed");
        assert!(!phase::active());
    }
    Ok(())
}

pub(super) fn fixture_bridge_controls() -> TestResult {
    let root = root();
    let cases = history::Registry::read()?.cases()?;
    for (target, old_hash, count) in [
        (
            "cli_profile_parity",
            "656a8fc05ffd03f89914c586cb0fa2bc66ffde8c7f23d292269a4c702f904fe9",
            0,
        ),
        (
            "config_parity",
            "3bdc096885588ad4640650934e1118c5068c112afb045d9815be6586f4432c1a",
            2,
        ),
        (
            "config_parity",
            "a13add91f09aca8457fee8f40e50e2bc999808f9282c0a068a51a395afd24574",
            5,
        ),
        (
            "integer_seed_parity",
            "a00dffeec7f9fc93972b58cc4696958b5f4f7d6a2e37b7b90fe708a7365107cb",
            1,
        ),
        (
            "lock_interop_parity",
            "48b2c974fbf8761af26708db181fe5fae3e974216dbb6a73bc68a95a538b3b84",
            5,
        ),
        (
            "repo_lookup_parity",
            "3267e368991ce775f580b66f2068211d2835dddcf98eb37c205a2e371386d406",
            3,
        ),
        (
            "schedule_store_parity",
            "0419aa623eb9ec63e9d442af7e683756e7d4e04436c56ef0537691c6386504a4",
            2,
        ),
    ] {
        let path = format!("engine-rust/tests/{target}.rs");
        let (case, source) = cases
            .iter()
            .filter(|case| case.target == target || count == 0)
            .find_map(|case| {
                history::case_sources(case)
                    .ok()?
                    .remove(&path)
                    .filter(|source| source.sha256 == old_hash)
                    .map(|source| (case, source))
            })
            .ok_or("Reviewed historical fixture case missing")?;
        let current = fs::read(root.join(&path))?;
        let old = ci::git(&root, &["show", &format!("{}:{path}", source.commit)])?;
        assert_eq!(ci::sha(&old), old_hash);
        if count == 0 {
            // This companion is never selected by an owning --test command;
            // its literal Git bytes need no transport bridge.
            assert!(
                ci::history_compat::fixture_replacement(
                    &root, case, &path, &source, &current, &old
                )?
                .is_none()
            );
            continue;
        }
        let bridge =
            ci::history_compat::fixture_replacement(&root, case, &path, &source, &current, &old)?
                .ok_or("Reviewed fixture bridge missing")?;
        assert_eq!(bridge.receipt["mode"], "reviewed-native-fixture-bridge");
        assert_eq!(bridge.receipt["literal_historical_execution"], false);
        assert_eq!(
            bridge.receipt["original_tests"]
                .as_array()
                .ok_or("Original names missing")?
                .len(),
            count
        );
        assert_eq!(
            bridge.receipt["mutated_after_sha256"],
            ci::sha(&bridge.bytes)
        );
        let changed = [current.as_slice(), b"\n// unreviewed change"].concat();
        assert!(
            ci::history_compat::fixture_replacement(&root, case, &path, &source, &changed, &old)
                .is_err()
        );
        let mut wrong = source.clone();
        wrong.sha256 = "0".repeat(64);
        assert!(
            ci::history_compat::fixture_replacement(&root, case, &path, &wrong, &current, &old)?
                .is_none()
        );
        for (production, selected) in &case.files {
            if production.starts_with("engine-rust/src/") {
                let selected = history::Source {
                    commit: case.commit.clone(),
                    sha256: selected.clone(),
                };
                assert!(
                    ci::history_compat::fixture_replacement(
                        &root, case, production, &selected, &current, &old
                    )?
                    .is_none()
                );
                assert!(
                    ci::history_compat::companion_replacement(case, production, &selected, &old)?
                        .is_none()
                );
            }
        }
    }
    Ok(())
}
