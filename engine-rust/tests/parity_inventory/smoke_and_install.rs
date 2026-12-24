//! Contract tests covering container smoke state machines, SDK smoke & owned_exec,
//! Scrapling install/parser_check, Cloak acquisition routes, native password input guards,
//! and human-mode CLI presentation/v050 command branches.
use axum::{
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use numera_core::{
    browser::container_smoke::{self, Driver, PAGE_TEXT, Phase},
    cli::{application::Application, output::Output},
    http::acquisition_routes::{Service as AcqService, router_with_service},
    integrations::scrapling_updates::testing as su,
    native_password,
    ownership::registry::Registry,
    storage::repo::ProfileRepo,
};
use serde_json::{Map, Value, json};
use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs,
    future::Future,
    io::{self, Read, Write},
    net::TcpListener,
    path::Path,
    pin::Pin,
    sync::{Arc, Mutex},
    thread,
};
use tower::ServiceExt;

use super::common;

static ENV_LOCK: Mutex<()> = Mutex::new(());

#[cfg(feature = "native-browser")]
struct EnvGuard {
    saved: Vec<(&'static str, Option<OsString>)>,
}

#[cfg(feature = "native-browser")]
impl EnvGuard {
    #[allow(unsafe_code)]
    fn set(pairs: &[(&'static str, Option<&OsString>)]) -> Self {
        let mut saved = Vec::with_capacity(pairs.len());
        for (key, value) in pairs {
            saved.push((*key, std::env::var_os(key)));
            match value {
                Some(v) => unsafe { std::env::set_var(key, v) },
                None => unsafe { std::env::remove_var(key) },
            }
        }
        Self { saved }
    }
}

#[cfg(feature = "native-browser")]
impl Drop for EnvGuard {
    #[allow(unsafe_code)]
    fn drop(&mut self) {
        for (key, prev) in self.saved.drain(..).rev() {
            match prev {
                Some(v) => unsafe { std::env::set_var(key, v) },
                None => unsafe { std::env::remove_var(key) },
            }
        }
    }
}

struct MockSmokeDriver {
    version: String,
    non_root: bool,
    start_val: Value,
    text_val: Value,
    eval_val: Value,
    conn_val: Value,
    fail_phase: Option<Phase>,
    seen: Vec<Phase>,
}

impl MockSmokeDriver {
    fn happy(exe: &Path) -> Self {
        Self {
            version: "1.52.0".into(),
            non_root: true,
            start_val: json!(exe.to_string_lossy()),
            text_val: json!(PAGE_TEXT),
            eval_val: json!(42),
            conn_val: Value::Bool(false),
            fail_phase: None,
            seen: Vec::new(),
        }
    }
}

impl Driver for MockSmokeDriver {
    fn installed_version(&self) -> io::Result<String> {
        Ok(self.version.clone())
    }
    fn non_root(&self) -> io::Result<bool> {
        Ok(self.non_root)
    }
    fn perform(&mut self, phase: Phase) -> Pin<Box<dyn Future<Output = io::Result<Value>> + '_>> {
        self.seen.push(phase);
        let res = if self.fail_phase == Some(phase) {
            Err(io::Error::other("injected smoke failure"))
        } else {
            match phase {
                Phase::Start => Ok(self.start_val.clone()),
                Phase::Text => Ok(self.text_val.clone()),
                Phase::Evaluate => Ok(self.eval_val.clone()),
                Phase::ConnectionCheck => Ok(self.conn_val.clone()),
                _ => Ok(Value::Null),
            }
        };
        Box::pin(async move { res })
    }
}

#[test]
fn container_smoke_state_machine_and_logged_contracts() -> Result<(), Box<dyn std::error::Error>> {
    assert!(container_smoke::exact_version("1.52.0"));
    for bad in ["", "1.2", "1.2.3.4", "1.a.0", "123456789.0.0"] {
        assert!(!container_smoke::exact_version(bad), "bad={bad}");
    }

    let tmp = common::TempDirectory::new("container-smoke-contract")?;
    let root = tmp.path().join("browsers");
    let logs = tmp.path().join("logs");
    let outside = tmp.path().join("outside-bin");
    fs::create_dir_all(&root)?;
    fs::create_dir_all(&logs)?;
    let exe = root.join("chromium");
    fs::write(&exe, b"#!/bin/sh\n")?;
    fs::write(&outside, b"outside")?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&exe, fs::Permissions::from_mode(0o644))?;
        assert!(container_smoke::image_executable(&root, &exe).is_err());
        fs::set_permissions(&exe, fs::Permissions::from_mode(0o755))?;
    }
    assert!(container_smoke::image_executable(&root, &exe).is_ok());
    assert!(container_smoke::image_executable(&root, &root).is_err());
    assert!(container_smoke::image_executable(&root, &outside).is_err());

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;

    let mut d = MockSmokeDriver::happy(&exe);
    assert_eq!(
        rt.block_on(container_smoke::logged(&mut d, "1.52.0", &root, &logs)),
        0
    );
    assert_eq!(d.seen.len(), 12);

    let mut d = MockSmokeDriver::happy(&exe);
    assert_eq!(
        rt.block_on(container_smoke::logged(&mut d, "bad", &root, &logs)),
        1
    );

    let mut d = MockSmokeDriver::happy(&exe);
    d.version = "1.51.0".into();
    assert!(
        rt.block_on(container_smoke::check(&mut d, "1.52.0", &root))
            .is_err()
    );

    let mut d = MockSmokeDriver::happy(&exe);
    d.non_root = false;
    assert!(
        rt.block_on(container_smoke::check(&mut d, "1.52.0", &root))
            .is_err()
    );

    let mut d = MockSmokeDriver::happy(&exe);
    d.start_val = Value::Null;
    assert!(
        rt.block_on(container_smoke::check(&mut d, "1.52.0", &root))
            .is_err()
    );

    let mut d = MockSmokeDriver::happy(&exe);
    d.text_val = json!("unexpected");
    assert!(
        rt.block_on(container_smoke::check(&mut d, "1.52.0", &root))
            .is_err()
    );
    assert!(d.seen.contains(&Phase::ClosePage));
    assert!(d.seen.contains(&Phase::Stop));

    let mut d = MockSmokeDriver::happy(&exe);
    d.eval_val = json!(99);
    assert!(
        rt.block_on(container_smoke::check(&mut d, "1.52.0", &root))
            .is_err()
    );

    for fail in [
        Phase::ClosePage,
        Phase::CloseContext,
        Phase::CloseBrowser,
        Phase::Stop,
    ] {
        let mut d = MockSmokeDriver::happy(&exe);
        d.fail_phase = Some(fail);
        assert!(
            rt.block_on(container_smoke::check(&mut d, "1.52.0", &root))
                .is_err()
        );
    }

    let mut d = MockSmokeDriver::happy(&exe);
    d.conn_val = Value::Bool(true);
    assert!(
        rt.block_on(container_smoke::check(&mut d, "1.52.0", &root))
            .is_err()
    );

    tmp.cleanup()?;
    Ok(())
}

#[cfg(feature = "native-browser")]
#[test]
fn sdk_container_smoke_and_main_contracts() -> Result<(), Box<dyn std::error::Error>> {
    use numera_core::browser::sdk::container_smoke as sdk_smoke;
    let tmp = common::TempDirectory::new("sdk-smoke-contract")?;
    let exe = tmp.path().join("chrome");
    fs::write(&exe, b"bin")?;

    sdk_smoke::test_seams::report_failure_sample(
        Phase::Launch,
        Some(b"Authorization: Bearer tok\x01\nline"),
    );
    sdk_smoke::test_seams::report_failure_sample(Phase::Stop, None);
    let _ = sdk_smoke::Native::new();

    let empty = sdk_smoke::test_seams::for_test(exe.clone(), None);
    assert!(empty.installed_version().is_err());
    let mut native = sdk_smoke::test_seams::for_test(exe, Some("1.52.0"));
    assert_eq!(native.installed_version()?, "1.52.0");
    if cfg!(target_os = "linux") {
        let _ = native.non_root()?;
    } else {
        assert_eq!(
            native.non_root().map_err(|e| e.kind()),
            Err(io::ErrorKind::Unsupported)
        );
    }

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    for ok_phase in [
        Phase::ClosePage,
        Phase::CloseContext,
        Phase::CloseBrowser,
        Phase::ConnectionCheck,
        Phase::Stop,
    ] {
        assert!(rt.block_on(native.perform(ok_phase)).is_ok());
    }
    for err_phase in [
        Phase::Launch,
        Phase::Context,
        Phase::Page,
        Phase::Content,
        Phase::Text,
        Phase::Evaluate,
    ] {
        assert!(rt.block_on(native.perform(err_phase)).is_err());
    }

    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let log_dir = OsString::from(tmp.path().join("logs"));
    let ver = OsString::from("1.52.0");
    {
        let _guard = EnvGuard::set(&[
            ("NUMERA_SMOKE_LOG_DIR", Some(&log_dir)),
            ("NUMERA_CONTAINER_PLAYWRIGHT_VERSION", None),
        ]);
        assert_ne!(sdk_smoke::main(), std::process::ExitCode::SUCCESS);
    }
    {
        let _guard = EnvGuard::set(&[
            ("NUMERA_SMOKE_LOG_DIR", Some(&log_dir)),
            ("NUMERA_CONTAINER_PLAYWRIGHT_VERSION", Some(&ver)),
        ]);
        let _ = sdk_smoke::main();
    }
    tmp.cleanup()?;
    Ok(())
}

#[cfg(all(unix, feature = "native-browser"))]
#[test]
fn sdk_owned_exec_posix_contracts() -> Result<(), Box<dyn std::error::Error>> {
    use numera_core::browser::sdk::owned_exec_seams as oe;
    let tmp = common::TempDirectory::new("owned-exec-contract")?;
    let jobs_dir = tmp.path().join("root-a").join("jobs");
    let parent_jobs = tmp.path().join("root-b").join("jobs");
    let bad_parent_dir = tmp.path().join("root-b").join("other");
    fs::create_dir_all(&jobs_dir)?;
    fs::create_dir_all(&parent_jobs)?;
    fs::create_dir_all(&bad_parent_dir)?;
    let receipt = jobs_dir.join("job_1.units");
    let parent_receipt = parent_jobs.join("parent_1.units");
    let bad_parent = bad_parent_dir.join("bad_1.units");
    let exe = tmp.path().join("browser-bin");
    fs::write(&receipt, b"{}")?;
    fs::write(&parent_receipt, b"{}")?;
    fs::write(&bad_parent, b"{}")?;
    fs::write(&exe, b"#!/bin/sh\n")?;

    let _lock = ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    {
        let _g = EnvGuard::set(&[
            ("NUMERA_BROWSER_UNITS", None),
            ("NUMERA_BROWSER_EXECUTABLE", None),
            ("NUMERA_BROWSER_EXEC_OWNER", None),
            ("NUMERA_HELPER_UNITS", None),
            ("NUMERA_HELPER_SCOPE", None),
            ("NUMERA_PASSWORD", None),
        ]);
        let mut opts = json!({});
        oe::prepare(&mut opts, "/missing")?;
        assert!(oe::enter().is_none());
    }

    let r_os = OsString::from(&receipt);
    let p_os = OsString::from(&parent_receipt);
    let bp_os = OsString::from(&bad_parent);
    let secret = OsString::from("should-not-leak");
    let scope = OsString::from("scope-1");
    let exe_os = OsString::from(&exe);
    let bad_owner = OsString::from("bad");
    let bad_owner_num = OsString::from("1:2:bad");
    let valid_owner = OsString::from(format!("{}:1:1", std::process::id()));
    let bad_parent_jobs = tmp.path().join("root-b").join("sessions");
    fs::create_dir_all(&bad_parent_jobs)?;
    let sessions_parent = bad_parent_jobs.join("sess_1.units");
    fs::write(&sessions_parent, b"{}")?;
    let sp_os = OsString::from(&sessions_parent);

    {
        let _g = EnvGuard::set(&[
            ("NUMERA_BROWSER_UNITS", Some(&r_os)),
            ("NUMERA_PASSWORD", Some(&secret)),
            ("NUMERA_HELPER_UNITS", None),
            ("NUMERA_HELPER_SCOPE", None),
        ]);
        let mut opts = json!({"channel": "chrome"});
        assert!(oe::prepare(&mut opts, exe.to_str().unwrap_or("")).is_err());

        let mut opts = json!({"headless": true, "channel": null});
        assert!(oe::prepare(&mut opts, exe.to_str().unwrap_or("")).is_err());

        let mut opts = json!({"executablePath": tmp.path().join("absent").to_string_lossy()});
        assert_eq!(
            oe::prepare(&mut opts, "").map_err(|e| e.kind()),
            Err(io::ErrorKind::NotFound)
        );

        let mut opts = json!({"executablePath": exe.to_string_lossy()});
        oe::prepare(&mut opts, "")?;
        let envs = opts["env"].as_array().ok_or("missing env")?;
        assert!(!envs.iter().any(|e| e["name"] == "NUMERA_PASSWORD"));
        assert!(envs.iter().any(|e| e["name"] == "PW_LANG_NAME"));
        assert!(
            envs.iter()
                .any(|e| e["name"] == "NUMERA_BROWSER_EXEC_OWNER")
        );
    }

    {
        let _g = EnvGuard::set(&[
            ("NUMERA_BROWSER_UNITS", Some(&r_os)),
            ("NUMERA_HELPER_UNITS", Some(&p_os)),
            ("NUMERA_HELPER_SCOPE", Some(&scope)),
        ]);
        let mut opts = json!({"executablePath": exe.to_string_lossy()});
        oe::prepare(&mut opts, "")?;
        let envs = opts["env"].as_array().ok_or("missing env")?;
        assert!(
            envs.iter()
                .any(|e| e["name"] == "NUMERA_BROWSER_PARENT_UNITS")
        );
        assert!(
            envs.iter()
                .any(|e| e["name"] == "NUMERA_BROWSER_PARENT_SCOPE")
        );
    }

    {
        let _g = EnvGuard::set(&[
            ("NUMERA_BROWSER_UNITS", Some(&r_os)),
            ("NUMERA_HELPER_UNITS", Some(&sp_os)),
        ]);
        let mut opts = json!({"executablePath": exe.to_string_lossy()});
        assert!(oe::prepare(&mut opts, "").is_err());
    }
    let _ = bp_os;

    for (units, owner) in [
        (None, None),
        (Some(&r_os), Some(&bad_owner)),
        (Some(&r_os), Some(&bad_owner_num)),
        (Some(&r_os), Some(&valid_owner)),
    ] {
        let _g = EnvGuard::set(&[
            ("NUMERA_BROWSER_EXECUTABLE", Some(&exe_os)),
            ("NUMERA_BROWSER_UNITS", units),
            ("NUMERA_BROWSER_EXEC_OWNER", owner),
        ]);
        assert_eq!(oe::enter(), Some(std::process::ExitCode::FAILURE));
    }

    tmp.cleanup()?;
    Ok(())
}

#[test]
fn scrapling_runtime_install_and_parser_check_contracts() -> Result<(), Box<dyn std::error::Error>>
{
    let tmp = common::TempDirectory::new("scrapling-install-contract")?;
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let addr = listener.local_addr()?;
    let srv = thread::spawn(move || {
        for _ in 0..3 {
            let Ok((mut stream, _)) = listener.accept() else {
                break;
            };
            let mut buf = [0u8; 1024];
            let n = stream.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]);
            let (status, body): (&str, Vec<u8>) = if req.contains("GET /big ") {
                ("200 OK", vec![b'a'; 1024])
            } else if req.contains("GET /missing ") {
                ("404 Not Found", b"nope".to_vec())
            } else {
                ("200 OK", b"wrong-wheel-bytes".to_vec())
            };
            let hdr = format!(
                "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            );
            let _ = stream.write_all(hdr.as_bytes());
            let _ = stream.write_all(&body);
        }
    });

    fs::create_dir_all(su::directory(tmp.path()))?;
    assert!(su::fetch(&format!("http://{addr}/big"), 64).is_err());
    assert!(su::fetch(&format!("http://{addr}/missing"), 64).is_err());
    let err = su::install_runtime(tmp.path(), &format!("http://{addr}/ok"), || false)
        .expect_err("hash mismatch must fail");
    assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    let _ = srv.join();

    let missing_py = tmp.path().join("no-such-python");
    let err = su::parser_check_path(missing_py.clone(), || false)
        .expect_err("missing python must fail parser_check");
    assert_eq!(err.kind(), io::ErrorKind::InvalidData);
    let _ = su::parser_check_path(missing_py, || true);

    tmp.cleanup()?;
    Ok(())
}

struct MockAcq {
    offer: io::Result<Value>,
    acquire: io::Result<Value>,
}

impl AcqService for MockAcq {
    fn offer(&self) -> io::Result<Value> {
        match &self.offer {
            Ok(v) => Ok(v.clone()),
            Err(e) => Err(io::Error::new(e.kind(), e.to_string())),
        }
    }
    fn acquire(&self, _root: &Path, _argv: &[String]) -> io::Result<Value> {
        match &self.acquire {
            Ok(v) => Ok(v.clone()),
            Err(e) => Err(io::Error::new(e.kind(), e.to_string())),
        }
    }
}

async fn send_req(
    app: axum::Router,
    method: Method,
    body: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut builder = Request::builder()
        .method(method)
        .uri("/api/engines/cloak/acquisition");
    let req_body = if let Some(v) = body {
        builder = builder.header("content-type", "application/json");
        Body::from(serde_json::to_vec(&v)?)
    } else {
        Body::empty()
    };
    let resp = app.oneshot(builder.body(req_body)?).await?;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 65_536).await?;
    let parsed = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    Ok((status, parsed))
}

#[test]
fn acquisition_routes_full_contracts() -> Result<(), Box<dyn std::error::Error>> {
    let tmp = common::TempDirectory::new("acq-routes-full-contract")?;
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;

    let err_router = router_with_service(
        tmp.path().to_path_buf(),
        "",
        Arc::new(MockAcq {
            offer: Err(io::Error::other("broken")),
            acquire: Ok(json!({})),
        }),
    );
    let (st, v) = rt.block_on(send_req(err_router.clone(), Method::GET, None))?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(v["available"], false);
    let (st, _) = rt.block_on(send_req(err_router.clone(), Method::HEAD, None))?;
    assert_eq!(st, StatusCode::METHOD_NOT_ALLOWED);
    let (st, _) = rt.block_on(send_req(err_router, Method::POST, Some(json!({}))))?;
    assert_eq!(st, StatusCode::BAD_REQUEST);

    let unavail = router_with_service(
        tmp.path().to_path_buf(),
        "",
        Arc::new(MockAcq {
            offer: Ok(json!({"available": false, "reason": "no license"})),
            acquire: Ok(json!({})),
        }),
    );
    let (st, _) = rt.block_on(send_req(
        unavail,
        Method::POST,
        Some(json!({"offer_id": "abc", "approve": true})),
    ))?;
    assert_eq!(st, StatusCode::CONFLICT);

    let avail_mismatch = router_with_service(
        tmp.path().to_path_buf(),
        "",
        Arc::new(MockAcq {
            offer: Ok(json!({"available": true, "offer_id": "offer-1"})),
            acquire: Ok(json!({"installed": true})),
        }),
    );
    let (st, _) = rt.block_on(send_req(
        avail_mismatch.clone(),
        Method::POST,
        Some(json!({"offer_id": "other", "approve": true})),
    ))?;
    assert_eq!(st, StatusCode::CONFLICT);
    let (st, v) = rt.block_on(send_req(
        avail_mismatch,
        Method::POST,
        Some(json!({"offer_id": "offer-1", "approve": true})),
    ))?;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(v["installed"], true);

    let busy = router_with_service(
        tmp.path().to_path_buf(),
        "",
        Arc::new(MockAcq {
            offer: Ok(json!({"available": true, "offer_id": "offer-1"})),
            acquire: Err(io::Error::new(io::ErrorKind::WouldBlock, "busy")),
        }),
    );
    let (st, _) = rt.block_on(send_req(
        busy,
        Method::POST,
        Some(json!({"offer_id": "offer-1", "approve": true})),
    ))?;
    assert_eq!(st, StatusCode::CONFLICT);

    let failed = router_with_service(
        tmp.path().to_path_buf(),
        "",
        Arc::new(MockAcq {
            offer: Ok(json!({"available": true, "offer_id": "offer-1"})),
            acquire: Err(io::Error::other("vendor boom")),
        }),
    );
    let (st, _) = rt.block_on(send_req(
        failed,
        Method::POST,
        Some(json!({"offer_id": "offer-1", "approve": true})),
    ))?;
    assert_eq!(st, StatusCode::INTERNAL_SERVER_ERROR);

    let unauth = router_with_service(
        tmp.path().to_path_buf(),
        "secret-token-value",
        Arc::new(MockAcq {
            offer: Ok(json!({"available": true, "offer_id": "offer-1"})),
            acquire: Ok(json!({"installed": true})),
        }),
    );
    let (st, _) = rt.block_on(send_req(
        unauth,
        Method::POST,
        Some(json!({"offer_id": "offer-1", "approve": true})),
    ))?;
    assert_eq!(st, StatusCode::UNAUTHORIZED);

    tmp.cleanup()?;
    Ok(())
}

#[test]
fn native_password_and_human_presentation_contracts() -> Result<(), Box<dyn std::error::Error>> {
    use std::sync::atomic::AtomicBool;
    let cancel = Arc::new(AtomicBool::new(false));
    let as_map = |v: Value| v.as_object().cloned().unwrap_or_default();

    assert!(native_password::prepare(&as_map(json!({"command": "list"})), cancel.clone()).is_ok());
    assert!(
        native_password::prepare(
            &as_map(json!({"command": "vault", "vault_command": "enable", "json": true})),
            cancel.clone(),
        )
        .is_ok()
    );
    assert!(
        native_password::prepare(
            &as_map(json!({"command": "vault", "vault_command": "change", "detach": true})),
            cancel.clone(),
        )
        .is_ok()
    );
    assert!(
        native_password::prepare(
            &as_map(json!({"command": "vault", "vault_command": "enable", "password": "pw"})),
            cancel.clone(),
        )
        .is_ok()
    );
    assert!(
        native_password::prepare(
            &as_map(json!({"command": "vault", "vault_command": "change", "password": "pw", "new_password": "nw"})),
            cancel.clone(),
        )
        .is_ok()
    );
    assert!(
        native_password::prepare(
            &as_map(json!({"command": "vault", "vault_command": "resume", "password": "pw", "new_password": "nw"})),
            cancel.clone(),
        )
        .is_ok()
    );
    // Pre-cancelled token exercises read/abort cleanly without blocking on a live console.
    let _ = native_password::prepare(
        &as_map(json!({"command": "vault", "vault_command": "resume", "password": "pw"})),
        Arc::new(AtomicBool::new(true)),
    );

    let tmp = common::TempDirectory::new("human-presentation-contract")?;
    let root = tmp.path();
    let repo = ProfileRepo::new(root.to_path_buf(), None);
    let sessions = Registry::new(root.to_path_buf(), "test-host".into(), None)?;
    let mut installed = BTreeMap::new();
    installed.insert("playwright".into(), true);
    let app = Application {
        root,
        home: root,
        repo: &repo,
        installed: &installed,
        host: "test-host",
        password: None,
        environment_token: false,
        sessions: &sessions,
        browser: None,
    };

    let run = |v: Value| {
        let args: Map<String, Value> = v.as_object().cloned().unwrap_or_default();
        let mut out = Output::new(Vec::new(), Vec::new(), false, false);
        app.execute_with_output(
            &args,
            1_700_000_000.0,
            |_| Ok(true),
            || false,
            || Ok(String::new()),
            &mut out,
        )
    };

    for err_cmd in [
        json!({}),
        json!({"command": "list", "detach": true}),
        json!({"command": "unknown-cmd"}),
        json!({"command": "attach", "ref": "x", "port": 9222}),
        json!({"command": "launch", "ref": "x"}),
        json!({"command": "cookies", "cookies_command": "list", "ref": "x"}),
        json!({"command": "schedule", "schedule_command": "run-due"}),
    ] {
        assert!(run(err_cmd).is_err());
    }

    let created = run(json!({"command": "create", "name": "HumanProf", "os": "Windows"}))?;
    assert_eq!(created.exit, 0);
    let pid = created.payload["id"]
        .as_str()
        .unwrap_or("HumanProf")
        .to_owned();

    for ok_cmd in [
        json!({"command": "list"}),
        json!({"command": "show", "ref": pid}),
        json!({"command": "stop", "ref": pid}),
        json!({"command": "capabilities"}),
        json!({"command": "support"}),
        json!({"command": "scrapling", "scrapling_command": "status"}),
        json!({"command": "engines"}),
        json!({"command": "config", "config_command": "show"}),
        json!({"command": "folder", "folder_command": "list"}),
        json!({"command": "jobs", "jobs_command": "list"}),
        json!({"command": "health"}),
        json!({"command": "collisions"}),
        json!({"command": "token", "token_command": "list"}),
        json!({"command": "schedule", "schedule_command": "list"}),
        json!({"command": "ext", "ext_command": "list", "ref": pid}),
        json!({"command": "pool", "pool_command": "list"}),
        json!({"command": "audit-fingerprint"}),
        json!({"command": "search", "query": "Human"}),
        json!({"command": "cache", "cache_command": "status"}),
        json!({"command": "cache", "cache_command": "clean"}),
        json!({"command": "trash", "trash_command": "list"}),
    ] {
        let _ = run(ok_cmd);
    }

    let _ = run(json!({"command": "delete", "ref": [pid], "trash": true, "yes": true}));
    let c2 = run(json!({"command": "create", "name": "DeletePerm", "os": "Windows"}))?;
    let p2 = c2.payload["id"].as_str().unwrap_or("DeletePerm").to_owned();
    let _ = run(json!({"command": "delete", "ref": [p2], "yes": true}));

    tmp.cleanup()?;
    Ok(())
}
