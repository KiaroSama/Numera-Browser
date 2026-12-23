use super::*;

pub(super) fn projection(damage: &str) -> TestResult {
    if damage == "None" && super::super::progress_support::child()? {
        return Ok(());
    }
    if damage == "None" && streamed_child()? {
        return Ok(());
    }
    let tmp = Temp::new("compiler-projection")?;
    let path = tmp
        .0
        .join("engine-rust/target/debug/deps/libnumera_core-0123456789abcdef.rlib");
    let mut tick = 0;
    let scope = phase::Scope::with_projection(
        phase::Projection::with_clock(&tmp.0, 7, move || {
            tick += 100;
            tick
        }),
        true,
    );
    let mut receipt = artifact(&tmp.0, &path, damage == "fresh");
    if damage == "foreign" {
        receipt["manifest_path"] = json!(tmp.0.join("foreign/Cargo.toml"));
    } else if damage == "wrong-file" {
        receipt["filenames"] = json!([path.with_file_name("foreign.rlib")]);
    }
    if damage == "reordered" {
        event(&scope, &receipt)?;
    }
    if !["missing", "fresh"].contains(&damage) {
        event(&scope, &trace(&tmp.0, &path))?;
    }
    if damage == "duplicate" {
        event(&scope, &trace(&tmp.0, &path))?;
    }
    if damage == "malformed" {
        scope.line("{\"private malformed compiler data");
    }
    if damage != "reordered" {
        event(&scope, &receipt)?;
    }
    event(
        &scope,
        &json!({"reason":"build-script-executed","env":[["PRIVATE_VALUE","never-publish"]]}),
    )?;
    if damage != "unfinished" {
        event(&scope, &json!({"reason":"build-finished","success":true}))?;
    }
    scope.line("running 1 test");
    let (result, rows) = scope.finish(Ok(()), Ok(0));
    result?;
    assert!(!phase::active());
    let joined = rows.join("\n");
    for forbidden in [
        tmp.0.to_string_lossy().as_ref(),
        "private directory",
        "never-publish",
        "PRIVATE_VALUE",
        "manifest_path",
        "numera_core-",
    ] {
        assert!(
            !joined.contains(forbidden),
            "compiler projection published raw metadata"
        );
    }
    assert!(rows.contains(&"running 1 test".into()));
    let status = if damage == "None" {
        "complete"
    } else if damage == "fresh" {
        "fresh"
    } else {
        "unavailable"
    };
    let summary = rows.last().expect("summary");
    assert!(summary.contains(&format!("status={status}")));
    assert!(summary.contains("receipt-interval-not-exclusive-compiler"));
    if damage == "None" {
        assert!(
            rows.iter()
                .any(|s| s.contains("event=archive-start elapsed_ns=100"))
        );
        assert!(rows.iter().any(|s| {
            s.contains("event=archive-complete elapsed_ns=200 archive_to_artifact_ns=100")
        }));
        let launcher = console_free_fixture(&tmp)?;
        live_stream(launcher.as_deref())?;
        super::super::progress_support::controls(launcher.as_deref())?;
    }
    Ok(())
}
// This is a native libtest child, never a product environment branch. A local
// acknowledgment makes the two real pipe receipts observably separate.
pub(super) fn streamed_child() -> ci::Result<bool> {
    const MARKER: &str = "NUMERA_COMPILER_STREAM_TEST";
    let name = std::thread::current().name().unwrap_or("").to_owned();
    if std::env::var(MARKER).as_deref() != Ok(name.as_str()) {
        return Ok(false);
    }
    let root = PathBuf::from(
        std::env::var_os("NUMERA_COMPILER_STREAM_ROOT").ok_or("fixture root missing")?,
    );
    let path = root.join("engine-rust/target/debug/deps/libnumera_core-0123456789abcdef.rlib");
    let mut peer = std::net::TcpStream::connect(std::env::var("NUMERA_COMPILER_STREAM_SOCKET")?)?;
    peer.set_read_timeout(Some(Duration::from_secs(3)))?;
    writeln!(std::io::stderr(), "{}", trace(&root, &path))?;
    std::io::stderr().flush()?;
    let mut ack = [0];
    peer.read_exact(&mut ack)?;
    std::thread::sleep(Duration::from_millis(25));
    writeln!(std::io::stderr(), "{}", artifact(&root, &path, false))?;
    writeln!(
        std::io::stderr(),
        "{}",
        json!({"reason":"build-finished","success":true})
    )?;
    Ok(true)
}
pub(super) fn live_stream(launcher: Option<&Path>) -> TestResult {
    let tmp = Temp::new("compiler-stream")?;
    let name = std::thread::current()
        .name()
        .ok_or("test name missing")?
        .to_owned();
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    listener.set_nonblocking(true)?;
    let mut command = fixture_command(&std::env::current_exe()?, launcher);
    command
        .args(["--exact", &name, "--nocapture", "--test-threads=1"])
        .env("NUMERA_COMPILER_STREAM_TEST", &name)
        .env("NUMERA_COMPILER_STREAM_ROOT", &tmp.0)
        .env(
            "NUMERA_COMPILER_STREAM_SOCKET",
            listener.local_addr()?.to_string(),
        );
    let mut units = Units::new(&tmp.0, &mut command)?;
    let scope = phase::Scope::new(&tmp.0, 0, true);
    let mut acked = false;
    let mut callback_error = None;
    let output = units.run_observed_streamed(
        &mut command,
        capture::Limits {
            wall: Duration::from_secs(5),
            idle: Duration::from_secs(3),
            bytes: 262144,
            cleanup: Duration::from_secs(3),
        },
        || false,
        |_, _| {},
        |index, bytes| {
            if index == 1 {
                phase::observe_current(index, bytes);
                if !acked && bytes.contains(&b'\n') {
                    let end = std::time::Instant::now() + Duration::from_secs(2);
                    loop {
                        match listener.accept() {
                            Ok((mut peer, _)) => {
                                if let Err(error) = peer.write_all(b"1") {
                                    callback_error = Some(error);
                                }
                                acked = true;
                                break;
                            }
                            Err(e)
                                if e.kind() == io::ErrorKind::WouldBlock
                                    && std::time::Instant::now() < end =>
                            {
                                std::thread::sleep(Duration::from_millis(2))
                            }
                            Err(e) => {
                                callback_error = Some(e);
                                break;
                            }
                        }
                    }
                }
            }
        },
    )?;
    units.settle(Duration::from_secs(2))?;
    if let Some(error) = callback_error {
        return Err(error.into());
    }
    assert_eq!(output.exit, 0, "native streaming fixture failed");
    let (result, rows) = scope.finish(Ok(()), Ok(0));
    result?;
    assert!(rows.last().expect("summary").contains("status=complete"));
    let interval = rows
        .iter()
        .find_map(|line| line.split("archive_to_artifact_ns=").nth(1))
        .ok_or("live interval missing")?
        .parse::<u64>()?;
    assert!(
        interval >= 20_000_000,
        "compiler receipts were projected after buffering"
    );
    assert!(!rows.join("\n").contains("manifest_path"));
    Ok(())
}
pub(super) fn malformed(payload: Value) -> TestResult {
    let tmp = Temp::new("compiler-json")?;
    let scope = phase::Scope::new(&tmp.0, 0, true);
    event(&scope, &json!({"private":payload}))?;
    scope.line(&format!("{{{}", "private".repeat(10000)));
    let (result, rows) = scope.finish(Ok(()), Ok(0));
    result?;
    assert_eq!(rows.len(), 1);
    assert!(rows[0].contains("status=unavailable"));
    assert!(!rows[0].contains("private"));
    Ok(())
}
pub(super) fn scoped(enabled: bool, failure: bool) -> TestResult {
    let tmp = Temp::new("compiler-scope")?;
    let parent = BTreeMap::from([
        ("RUSTC_LOG".into(), "existing-filter".into()),
        (
            "RUSTC_LOG_OUTPUT_TARGET".into(),
            "private-existing-file".into(),
        ),
        ("RUSTC_LOG_FORMAT_JSON".into(), "prior-format".into()),
        ("RUSTC_LOG_BACKTRACE".into(), "prior-backtrace".into()),
    ]);
    let before = parent.clone();
    let outer = phase::Scope::new(&tmp.0, usize::MAX, true);
    let scope = phase::Scope::new(&tmp.0, 0, enabled);
    let mut command = Command::new("cargo");
    command.envs(&parent);
    phase::configure(&mut command, enabled);
    let mut actual = parent.clone();
    for (key, value) in command.get_envs() {
        let key = key.to_string_lossy().into_owned();
        if let Some(value) = value {
            actual.insert(key, value.to_string_lossy().into_owned());
        } else {
            actual.remove(&key);
        }
    }
    assert_eq!(actual, phase::environment(&parent, enabled));
    if enabled {
        assert_eq!(
            actual,
            BTreeMap::from([
                ("RUSTC_LOG".into(), format!("{}=info", phase::TARGET)),
                ("RUSTC_LOG_FORMAT_JSON".into(), "1".into()),
                ("RUSTC_LOG_COLOR".into(), "never".into())
            ])
        );
    } else {
        assert_eq!(actual, parent);
    }
    let original: Box<dyn std::error::Error + Send + Sync> = Box::new(io::Error::new(
        io::ErrorKind::TimedOut,
        "original proof error",
    ));
    let address = (&*original) as *const dyn std::error::Error as *const ();
    let result = if failure { Err(original) } else { Ok(()) };
    let (result, _) = scope.finish(result, Ok(0));
    if failure {
        let error = result.expect_err("original error");
        assert_eq!(
            (&*error) as *const dyn std::error::Error as *const (),
            address
        );
    } else {
        result?;
    }
    assert_eq!(parent, before);
    phase::observe_current(0, b"Owned untouched subscriber\n");
    let (result, rows) = outer.finish(Ok(()), Ok(0));
    result?;
    assert!(rows.contains(&"Owned untouched subscriber".into()));
    assert!(!phase::active());
    assert!(!tmp.0.join("private-existing-file").exists());
    Ok(())
}
