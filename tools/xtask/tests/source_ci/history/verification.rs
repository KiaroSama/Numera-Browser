use super::*;

pub(super) fn failure(damage: &str) -> TestResult {
    let case = &history::Registry::read()?.cases()?[0];
    let mut evidence = evidence::Failure::new(&case.test, &case.symptom);
    for line in failed_transcript(&case.test, &case.symptom).lines() {
        let removed = match damage {
            "empty" => line == "running 1 test",
            "name" => line == format!("test {} ... FAILED", case.test),
            "symptom" => line.starts_with("assertion left == right failed:"),
            "summary" => line.starts_with("test result:"),
            _ => false,
        };
        if !removed {
            evidence.accept(line);
        }
    }
    verdict(
        evidence.verify(if damage == "exit" { 0 } else { 101 }),
        damage == "None",
    );
    if damage == "None" {
        let good = failed_transcript(&case.test, &case.symptom);
        let unrelated = failed_transcript(&case.test, "unrelated production assertion");
        let compiler = json!({"reason":"compiler-message","message":{"rendered":case.symptom}});
        for poisoned in [
            format!("{compiler}\n{unrelated}"),
            unrelated.replace(
                &format!("thread '{}'", case.test),
                &format!("earlier printed {}\nthread '{}'", case.symptom, case.test),
            ),
            format!("{good}{good}"),
            good.replacen("running 1 test", "running 2 tests", 1),
            good.replace(
                &format!("thread '{}'", case.test),
                "thread 'unrelated_worker'",
            ),
            good.replace("failures:\n    ", "failures:\n    unrelated_test\n    "),
            unrelated.replace(
                "unrelated production assertion",
                &format!(
                    "unrelated production assertion\n  left: {{\"data\":\"{}\"}}",
                    case.symptom
                ),
            ),
            good.replace(
                &format!("test {} ... FAILED", case.test),
                &format!("test unrelated ... FAILED\ntest {} ... FAILED", case.test),
            ),
        ] {
            let mut refused = evidence::Failure::new(&case.test, &case.symptom);
            for line in poisoned.lines() {
                refused.accept(line);
            }
            assert!(
                refused.verify(101).is_err(),
                "Unrelated or mixed transcript manufactured a named RED proof"
            );
        }
    }
    Ok(())
}
pub(super) fn hosted(damage: &str) -> TestResult {
    let sha = "a".repeat(40);
    let wrong = "b".repeat(40);
    verdict(
        history::hosted_clean(
            if damage == "local" { "false" } else { "true" },
            if damage == "repository" {
                "other/repository"
            } else {
                "KiaroSama/Numera-Browser"
            },
            if damage == "sha" { "invalid" } else { &sha },
            if damage == "head" { &wrong } else { &sha },
            damage != "dirty",
        ),
        damage == "None",
    );
    Ok(())
}
pub(super) fn restoration(
    (target, incremental, damage, platform): (&str, Option<&str>, &str, &str),
) -> TestResult {
    let temp = Temp::new("historical")?;
    let current = b"fixed production bytes\n";
    let historical = b"historical production bytes\n";
    let fixed_test = b"fixed test bytes\n";
    let old_test = b"original assertion bytes\n";
    let source = temp.write("engine-rust/src/models.rs", current)?;
    let companion = temp.write("engine-rust/tests/config_parity.rs", fixed_test)?;
    let mut case = history::Registry::read()?.cases()?[0].clone();
    case.target = target.into();
    case.files = BTreeMap::from([("engine-rust/src/models.rs".into(), ci::sha(historical))]);
    case.companions = BTreeMap::from([(
        "engine-rust/tests/config_parity.rs".into(),
        history::Source {
            commit: "b".repeat(40),
            sha256: ci::sha(old_test),
        },
    )]);
    case.platform = Some(platform.into());
    let mut excluded = case.clone();
    excluded.platform = Some(
        if platform == "win32" {
            "linux"
        } else {
            "win32"
        }
        .into(),
    );
    excluded.commit = "excluded-source-must-not-be-read".into();
    let mut inputs = BTreeMap::from([
        (
            (
                case.commit.clone(),
                "engine-rust/src/models.rs".into(),
                ci::sha(historical),
            ),
            if damage == "integrity" {
                b"changed".to_vec()
            } else {
                historical.to_vec()
            },
        ),
        (
            (
                "b".repeat(40),
                "engine-rust/tests/config_parity.rs".into(),
                ci::sha(old_test),
            ),
            if damage == "companion" {
                b"changed".to_vec()
            } else {
                old_test.to_vec()
            },
        ),
    ]);
    let mut cases = vec![excluded, case.clone()];
    if damage == "None" {
        cases.push(case.clone());
    }
    let prior_incremental = std::env::var_os("CARGO_INCREMENTAL");
    let mut calls = 0;
    let mut compiled = 0;
    let result = history::prove_cases_with(
        &temp.0,
        &cases,
        platform,
        &mut inputs,
        |compile, case, command| {
            assert_eq!(fs::read(&source)?, historical);
            assert_eq!(fs::read(&companion)?, old_test);
            let argv = command
                .get_args()
                .map(|arg| arg.to_string_lossy().into_owned())
                .collect::<Vec<_>>();
            assert!(argv.contains(&"--locked".into()) && argv.contains(&"--offline".into()));
            assert_eq!(
                argv.iter().filter(|arg| arg.as_str() == "--config").count(),
                1
            );
            assert!(argv.contains(&"profile.dev.package.numera-core.opt-level=0".into()));
            assert!(argv.contains(&"--timings".into()));
            assert_eq!(
                command
                    .get_envs()
                    .find(|(key, _)| *key == "CARGO_INCREMENTAL")
                    .and_then(|(_, value)| value),
                Some(std::ffi::OsStr::new("0"))
            );
            if let Some(prior) = incremental {
                assert!(["0", "1"].contains(&prior));
            }
            if compile {
                compiled += 1;
                assert_eq!(argv.last().map(String::as_str), Some("--no-run"));
                if damage == "warm" {
                    return Err(io::Error::other("fixture compiler failure").into());
                }
                return Ok(ci::owned::Output {
                    command: capture::Output {
                        exit: 0,
                        stdout: Vec::new(),
                        stderr: Vec::new(),
                    },
                    memory: Value::Null,
                });
            }
            calls += 1;
            assert_eq!(
                &argv[argv.len() - 4..],
                &[
                    case.test.clone(),
                    "--exact".into(),
                    "--test-threads=1".into(),
                    "--color=never".into()
                ]
            );
            assert_eq!(
                argv.contains(&"--message-format=json".into()),
                platform == "win32"
            );
            if damage == "launch" {
                return Err(
                    io::Error::new(io::ErrorKind::TimedOut, "fixture runner timeout").into(),
                );
            }
            let output = failed_transcript(
                &case.test,
                if damage == "assertion" {
                    "unrelated failure"
                } else {
                    &case.symptom
                },
            );
            Ok(ci::owned::Output {
                command: capture::Output {
                    exit: 101,
                    stdout: output.into_bytes(),
                    stderr: Vec::new(),
                },
                memory: Value::Null,
            })
        },
    );
    assert_eq!(result.is_ok(), damage == "None", "{result:?}");
    assert_eq!(fs::read(source)?, current);
    assert_eq!(fs::read(companion)?, fixed_test);
    assert_eq!(std::env::var_os("CARGO_INCREMENTAL"), prior_incremental);
    assert_eq!(
        calls,
        if damage == "None" {
            2
        } else if ["integrity", "companion", "warm"].contains(&damage) {
            0
        } else {
            1
        }
    );
    assert_eq!(
        compiled,
        usize::from(!["integrity", "companion"].contains(&damage))
    );
    Ok(())
}
