//! Supplemental parity and runtime contract tests for non-SDK engine-rust modules.
use axum::{
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use numera_core::{
    cli::{self, output::Output},
    cloak_acquisition,
    http::acquisition_routes::{Service as AcqService, router_with_service},
    native_entry::dispatch,
    native_environment::Environment,
    ownership::resources::{
        ResourceEvidence, ResourceFailure, ResourceGuard, ResourceSnapshot, redact_diagnostics,
        require_natural_settlement, snapshot,
    },
    runtime_log::RuntimeLog,
};
use serde_json::{Value, json};
use std::{
    io,
    path::Path,
    sync::{Arc, atomic::AtomicBool},
};
use tower::ServiceExt;

use super::common;

struct MockAcqService {
    offer: io::Result<Value>,
    acquire: io::Result<Value>,
}

impl AcqService for MockAcqService {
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

#[test]
fn ownership_resources_and_cloak_helpers_contracts() -> Result<(), Box<dyn std::error::Error>> {
    let redacted = redact_diagnostics("plain text Authorization: Bearer secret-token-12345");
    assert!(redacted.contains("plain text"));
    assert!(!redacted.contains("secret-token-12345"));

    let clean = ResourceEvidence {
        before: ResourceSnapshot {
            handles: 10,
            threads: 2,
        },
        after: ResourceSnapshot {
            handles: 10,
            threads: 2,
        },
        panics: 0,
    };
    assert!(clean.clean());
    let leaked = ResourceEvidence {
        after: ResourceSnapshot {
            handles: 11,
            threads: 3,
        },
        panics: 1,
        ..clean
    };
    assert!(!leaked.clean());
    assert!(
        ResourceFailure::Residual(leaked)
            .to_string()
            .contains("handles_increased=true")
    );
    assert!(
        ResourceFailure::Observation(io::Error::other("boom"))
            .to_string()
            .contains("incomplete")
    );

    assert!(require_natural_settlement(true, Some(true)).is_ok());
    assert!(require_natural_settlement(true, None).is_err());
    assert!(require_natural_settlement(false, Some(true)).is_err());
    assert!(require_natural_settlement(true, Some(false)).is_err());

    let snap = snapshot();
    if cfg!(any(target_os = "linux", windows)) {
        assert!(snap.is_ok());
        let guard = ResourceGuard::new()?;
        let _ = guard.finish();
    }

    assert!(cloak_acquisition::version("145.0.7632.110").is_ok());
    assert!(cloak_acquisition::version("145.0.7632.110.2").is_ok());
    assert!(cloak_acquisition::version("bad").is_err());
    let offer = cloak_acquisition::unavailable_offer();
    assert_eq!(offer["available"], false);
    assert_eq!(offer["engine"], "cloak");

    let tmp = common::TempDirectory::new("cloak-helper-contract")?;
    assert!(cloak_acquisition::selected_binary(tmp.path()).is_err());
    let acq = cloak_acquisition::Acquisition::native_at(tmp.path());
    let cancel = AtomicBool::new(false);
    let mut non_engines = serde_json::Map::new();
    non_engines.insert("command".into(), "list".into());
    assert!(cloak_acquisition::command(&acq, &non_engines, &cancel)?.is_none());
    let mut offer_args = serde_json::Map::new();
    offer_args.insert("command".into(), "engines".into());
    offer_args.insert("cloak_offer".into(), true.into());
    let got_offer = cloak_acquisition::command(&acq, &offer_args, &cancel)?;
    assert!(got_offer.is_some());
    tmp.cleanup()?;
    Ok(())
}

#[test]
fn acquisition_http_routes_contracts() -> Result<(), Box<dyn std::error::Error>> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()?;
    rt.block_on(async {
        let tmp = common::TempDirectory::new("acq-routes-contract")?;
        let root = tmp.path().to_path_buf();
        let make_app = |svc: Arc<dyn AcqService>| router_with_service(root.clone(), "fixture-api", svc);

        let app_unavail = make_app(Arc::new(MockAcqService {
            offer: Ok(json!({"engine":"cloak","available":false,"installed":false,"reason":"missing","offer_id":null})),
            acquire: Ok(json!({})),
        }));
        let res = app_unavail
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::GET)
                    .uri("/api/engines/cloak/acquisition")
                    .header("authorization", "Bearer fixture-api")
                    .body(Body::empty())?,
            )
            .await?;
        assert_eq!(res.status(), StatusCode::OK);

        let bad_post = app_unavail
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/engines/cloak/acquisition")
                    .header("authorization", "Bearer fixture-api")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"approve":false}"#))?,
            )
            .await?;
        assert_eq!(bad_post.status(), StatusCode::BAD_REQUEST);

        let unavail_post = app_unavail
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/engines/cloak/acquisition")
                    .header("authorization", "Bearer fixture-api")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"offer_id":"o1","approve":true}"#))?,
            )
            .await?;
        assert_eq!(unavail_post.status(), StatusCode::CONFLICT);

        let app_err_offer = make_app(Arc::new(MockAcqService {
            offer: Err(io::Error::other("broken")),
            acquire: Ok(json!({})),
        }));
        let res_err = app_err_offer
            .oneshot(
                Request::builder()
                    .method(Method::GET)
                    .uri("/api/engines/cloak/acquisition")
                    .header("authorization", "Bearer fixture-api")
                    .body(Body::empty())?,
            )
            .await?;
        assert_eq!(res_err.status(), StatusCode::OK);
        let bytes = to_bytes(res_err.into_body(), 16 * 1024).await?;
        let val: Value = serde_json::from_slice(&bytes)?;
        assert_eq!(val["available"], false);

        let app_ok = make_app(Arc::new(MockAcqService {
            offer: Ok(json!({"engine":"cloak","available":true,"offer_id":"off-1"})),
            acquire: Ok(json!({"engine":"cloak","installed":true,"offer_id":"off-1"})),
        }));
        let mismatch = app_ok
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/engines/cloak/acquisition")
                    .header("authorization", "Bearer fixture-api")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"offer_id":"wrong","approve":true}"#))?,
            )
            .await?;
        assert_eq!(mismatch.status(), StatusCode::CONFLICT);

        let ok = app_ok
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/engines/cloak/acquisition")
                    .header("authorization", "Bearer fixture-api")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"offer_id":"off-1","approve":true}"#))?,
            )
            .await?;
        assert_eq!(ok.status(), StatusCode::OK);

        let app_busy = make_app(Arc::new(MockAcqService {
            offer: Ok(json!({"engine":"cloak","available":true,"offer_id":"off-2"})),
            acquire: Err(io::Error::new(io::ErrorKind::WouldBlock, "busy")),
        }));
        let busy = app_busy
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/engines/cloak/acquisition")
                    .header("authorization", "Bearer fixture-api")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"offer_id":"off-2","approve":true}"#))?,
            )
            .await?;
        assert_eq!(busy.status(), StatusCode::CONFLICT);

        let app_fail = make_app(Arc::new(MockAcqService {
            offer: Ok(json!({"engine":"cloak","available":true,"offer_id":"off-3"})),
            acquire: Err(io::Error::other("failed")),
        }));
        let failed = app_fail
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/engines/cloak/acquisition")
                    .header("authorization", "Bearer fixture-api")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"offer_id":"off-3","approve":true}"#))?,
            )
            .await?;
        assert_eq!(failed.status(), StatusCode::INTERNAL_SERVER_ERROR);

        tmp.cleanup()?;
        Ok::<(), Box<dyn std::error::Error>>(())
    })
}

#[test]
fn cli_application_crud_and_engine_binary_contracts() -> Result<(), Box<dyn std::error::Error>> {
    let tmp = common::TempDirectory::new("cli-app-crud-contract")?;
    let root = tmp.path();
    let run_cli = |args: Value| -> Result<i32, Box<dyn std::error::Error>> {
        let mut map = args.as_object().cloned().ok_or("missing args object")?;
        map.insert(
            "data_dir".into(),
            root.to_string_lossy().into_owned().into(),
        );
        let json_mode = map.get("json") == Some(&Value::Bool(true));
        let mut output = Output::new(Vec::new(), Vec::new(), json_mode, false);
        let env = Environment::discover()?;
        let log = RuntimeLog::new(root, "cli-app-contract");
        Ok(dispatch(
            &map,
            &[],
            &mut output,
            env,
            root,
            Arc::new(AtomicBool::new(false)),
            &log,
        )?)
    };

    for (args, expect_zero) in [
        (json!({"command": "engines", "json": true}), true),
        (json!({"command": "support", "json": true}), true),
        (json!({"command": "list"}), true),
        (
            json!({"command": "create", "name": "Alpha", "engine": "camoufox", "os": "Windows", "json": true}),
            true,
        ),
        (json!({"command": "list", "json": true}), true),
        (
            json!({"command": "show", "ref": "Alpha", "json": true}),
            true,
        ),
        (json!({"command": "check", "ref": "Alpha"}), true),
        (
            json!({"command": "edit", "ref": "Alpha", "tag": ["work"], "json": true}),
            true,
        ),
        (
            json!({"command": "regen", "ref": "Alpha", "os": "Linux", "locale": "en-US"}),
            true,
        ),
        (json!({"command": "collisions"}), true),
        (json!({"command": "health"}), true),
        (
            json!({"command": "folder", "folder_command": "list", "json": true}),
            true,
        ),
        (
            json!({"command": "folder", "folder_command": "create", "name": "Ops", "json": true}),
            true,
        ),
        (
            json!({"command": "folder", "folder_command": "rename", "old": "Ops", "new": "Team", "json": true}),
            true,
        ),
        (
            json!({"command": "folder", "folder_command": "delete", "name": "Team", "json": true}),
            true,
        ),
        (
            json!({"command": "pool", "pool_command": "list", "json": true}),
            true,
        ),
        (
            json!({"command": "workflow", "workflow_command": "list", "json": true}),
            true,
        ),
        (json!({"command": "default-engine", "json": true}), true),
        (
            json!({"command": "config", "config_command": "list", "json": true}),
            true,
        ),
        (
            json!({"command": "token", "token_command": "list", "json": true}),
            true,
        ),
        (
            json!({"command": "schedule", "schedule_command": "list", "json": true}),
            true,
        ),
        (
            json!({"command": "ext", "ext_command": "list", "ref": "Alpha", "json": true}),
            true,
        ),
        (
            json!({"command": "jobs", "jobs_command": "list", "json": true}),
            true,
        ),
        (
            json!({"command": "vault", "vault_command": "status", "json": true}),
            true,
        ),
        (json!({"command": "capabilities", "json": true}), true),
        (
            json!({"command": "scrapling", "scrapling_command": "status", "json": true}),
            true,
        ),
        (json!({"command": "show", "ref": "NoSuchProfile"}), false),
    ] {
        let label = args.to_string();
        let code = run_cli(args)?;
        assert_eq!(code == 0, expect_zero, "cli case {label} exited {code}");
    }

    let _ = cli::registry();

    let exe_name = if cfg!(windows) {
        "numera-engine.exe"
    } else {
        "numera-engine"
    };
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    if let Some(engine_bin) = [
        base.join("llvm-cov-int/llvm-cov-target/debug"),
        base.join("llvm-cov-int/debug"),
        base.join("llvm-cov-target/debug"),
        base.join("debug"),
    ]
    .into_iter()
    .map(|d| d.join(exe_name))
    .find(|p| p.is_file())
    {
        let info = std::process::Command::new(&engine_bin)
            .arg("--build-info")
            .status()?;
        assert!(info.code().is_some());
        let bad_verify = std::process::Command::new(&engine_bin)
            .arg("--verify-installation")
            .status()?;
        assert!(!bad_verify.success());
        let version = std::process::Command::new(&engine_bin)
            .arg("--version")
            .status()?;
        assert!(version.success());
    }
    tmp.cleanup()?;
    Ok(())
}

#[cfg(feature = "native-browser")]
#[test]
fn cloak_proxy_config_and_exit_ip_contracts() -> Result<(), Box<dyn std::error::Error>> {
    use numera_core::browser::sdk::cloak::proxy_test_seams as px;

    assert_eq!(px::proxy_config(None)?, (None, vec![], None));
    assert_eq!(px::proxy_config(Some(&Value::Null))?, (None, vec![], None));
    assert!(px::proxy_config(Some(&json!(123))).is_err());

    let (val, args, url) = px::proxy_config(Some(&json!("127.0.0.1:8080")))?;
    assert!(val.is_some());
    assert!(args.is_empty());
    assert_eq!(url.as_deref(), Some("http://127.0.0.1:8080"));

    let (val, args, url) = px::proxy_config(Some(&json!("http://proxy.example:8080")))?;
    assert!(val.is_some());
    assert!(args.is_empty());
    assert_eq!(url.as_deref(), Some("http://proxy.example:8080"));

    let (val, args, url) = px::proxy_config(Some(&json!(
        "http://user%20a:p%3Ass@Proxy.Example:8080/path?q=1#frag"
    )))?;
    assert!(val.is_none());
    assert_eq!(args.len(), 1);
    assert!(
        url.as_deref()
            .is_some_and(|u| u.starts_with("http://user%20a:p%3Ass@proxy.example:8080/path"))
    );

    let (_, _, url) = px::proxy_config(Some(&json!("http://alice@proxy.example:8080")))?;
    assert_eq!(url.as_deref(), Some("http://alice@proxy.example:8080"));

    let (_, _, url) = px::proxy_config(Some(&json!("http://u:p@[::1]:8080")))?;
    assert_eq!(url.as_deref(), Some("http://u:p@[::1]:8080"));

    let (val, args, url) = px::proxy_config(Some(&json!("socks5://user:pass@Proxy.Example:1080")))?;
    assert!(val.is_none());
    assert_eq!(args.len(), 1);
    assert_eq!(
        url.as_deref(),
        Some("socks5://user:pass@proxy.example:1080")
    );

    let (val, args, url) = px::proxy_config(Some(&json!("socks5h://proxy.example:1080")))?;
    assert!(val.is_none());
    assert_eq!(args.len(), 1);
    assert_eq!(url.as_deref(), Some("socks5h://proxy.example:1080"));

    let (_, _, url) = px::proxy_config(Some(&json!("http://[::1")))?;
    assert_eq!(url.as_deref(), Some("http://[::1"));

    let (val, args, url) = px::proxy_config(Some(&json!({
        "server": "http://proxy.example:8080/p?x=1;a=2",
        "username": "u%1",
        "password": "p@2",
        "bypass": "localhost",
    })))?;
    assert!(val.is_none());
    assert_eq!(args.len(), 2);
    assert!(url.as_deref().is_some_and(|u| u.contains("u%251:p%402@")));

    let (_, _, url) = px::proxy_config(Some(&json!({
        "server": "http://proxy.example:8080",
        "username": "u",
        "password": "",
    })))?;
    assert_eq!(url.as_deref(), Some("http://u@proxy.example:8080"));

    let (val, args, url) = px::proxy_config(Some(&json!({"server": "socks5://127.0.0.1:1080"})))?;
    assert!(val.is_none());
    assert_eq!(args.len(), 1);
    assert_eq!(url.as_deref(), Some("socks5://127.0.0.1:1080"));

    let (val, args, _) = px::proxy_config(Some(&json!({"server": "proxy.example:8080"})))?;
    assert!(val.is_some());
    assert!(args.is_empty());

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let map = |v: Value| v.as_object().cloned().unwrap_or_default();
    assert_eq!(
        rt.block_on(px::resolve_exit_ip(&map(
            json!({"resolved_exit_ip": "203.0.113.10"})
        )))?,
        Some("203.0.113.10".into())
    );
    assert!(
        rt.block_on(px::resolve_exit_ip(&map(
            json!({"resolved_exit_ip": "not-an-ip"})
        )))
        .is_err()
    );
    assert_eq!(rt.block_on(px::resolve_exit_ip(&map(json!({}))))?, None);
    assert_eq!(
        rt.block_on(px::resolve_exit_ip(&map(json!({
            "geoip": true,
            "timezone": "UTC",
            "locale": "en-US",
        }))))?,
        None
    );
    assert_eq!(
        rt.block_on(px::resolve_exit_ip(&map(json!({
            "geoip": true,
            "timezone_id": "UTC",
            "args": ["--lang=en-US"],
        }))))?,
        None
    );
    Ok(())
}

#[test]
fn automation_commands_workflow_profiles_and_update_contracts()
-> Result<(), Box<dyn std::error::Error>> {
    use numera_core::{
        cli::application::Application, ownership::registry::Registry, storage::repo::ProfileRepo,
    };
    use std::collections::BTreeMap;

    let tmp = common::TempDirectory::new("auto-cmd-contracts")?;
    let root = tmp.path();
    let repo = ProfileRepo::new(root.to_path_buf(), None);
    let sessions = Registry::new(root.to_path_buf(), "auto-host".into(), None)?;
    let mut installed = BTreeMap::new();
    installed.insert("playwright".into(), true);
    let app = Application {
        root,
        home: root,
        repo: &repo,
        installed: &installed,
        host: "auto-host",
        password: None,
        environment_token: false,
        sessions: &sessions,
        browser: None,
    };

    let run = |v: Value| {
        let args = v.as_object().cloned().unwrap_or_default();
        let mut out = Output::new(Vec::new(), Vec::new(), true, false);
        app.execute_with_output(
            &args,
            1_700_000_000.0,
            |_| Ok(true),
            || false,
            || Ok(String::new()),
            &mut out,
        )
    };

    let created = run(json!({"command": "create", "name": "AutoProf", "os": "Windows"}))?;
    assert_eq!(created.exit, 0);
    let pid = created.payload["id"]
        .as_str()
        .or_else(|| created.payload["profile"]["id"].as_str())
        .ok_or("create missing profile id")?
        .to_owned();

    assert_eq!(
        run(json!({"command": "engines", "engines_command": "status"}))?.exit,
        0
    );
    assert_eq!(run(json!({"command": "capabilities"}))?.exit, 0);
    let _ = run(json!({"command": "pages", "profile_id": pid}));
    let _ = run(json!({"command": "page", "profile": pid, "page_command": "bogus"}));

    assert_eq!(
        run(json!({"command": "workflow", "workflow_command": "list"}))?.exit,
        0
    );
    assert_eq!(
        run(json!({"command": "workflow", "workflow_command": "runs"}))?.exit,
        0
    );
    let _ = run(json!({
        "command": "workflow",
        "workflow_command": "save",
        "workflow": "not-json",
    }));
    let _ = run(json!({
        "command": "workflow",
        "workflow_command": "save",
        "workflow": "x".repeat(129 * 1024),
    }));
    let saved = run(json!({
        "command": "workflow",
        "workflow_command": "save",
        "workflow": json!({
            "id": "qa_auto_1",
            "name": "QA Auto",
            "kind": "qa",
            "steps": [{"action": "snapshot"}],
        }).to_string(),
    }));
    if let Ok(out) = saved
        && out.exit == 0
    {
        let _ =
            run(json!({"command": "workflow", "workflow_command": "delete", "id": "qa_auto_1"}));
    }
    for req in [
        json!({"command": "workflow", "workflow_command": "results", "run_id": "missing-run"}),
        json!({"command": "workflow", "workflow_command": "export", "run_id": "missing-run", "format": "json"}),
        json!({"command": "workflow", "workflow_command": "cancel", "run_id": "missing-run"}),
        json!({"command": "workflow", "workflow_command": "run", "id": "missing-wf", "profile_ids": [pid]}),
        json!({"command": "workflow", "workflow_command": "run", "id": "missing-wf", "profile_ids": [pid], "page_bindings": {pid.clone(): "pg_1"}}),
        json!({"command": "workflow", "workflow_command": "bogus"}),
        json!({"command": "fleet", "fleet_command": "bogus"}),
        json!({"command": "fleet", "fleet_command": "navigate", "profile_ids": [123]}),
        json!({"command": "profile", "id": pid}),
        json!({"command": "profiles", "profiles_command": "bogus"}),
        json!({"command": "update", "update_command": "apply"}),
        json!({"command": "update", "update_command": "bogus"}),
    ] {
        let _ = run(req);
    }

    assert_eq!(
        run(json!({"command": "profiles", "profiles_command": "capabilities", "id": pid}))?.exit,
        0
    );
    assert_eq!(
        run(json!({"command": "profiles", "profiles_command": "identity", "identity_command": "show", "id": pid}))?.exit,
        0
    );
    assert_eq!(
        run(json!({"command": "profiles", "profiles_command": "identity", "identity_command": "regenerate", "id": pid}))?.exit,
        1
    );
    let cam = run(
        json!({"command": "create", "name": "CamProf", "engine": "camoufox", "os": "Windows"}),
    )?;
    let cid = cam.payload["id"]
        .as_str()
        .or_else(|| cam.payload["profile"]["id"].as_str())
        .ok_or("create camoufox missing profile id")?
        .to_owned();
    assert_eq!(
        run(json!({"command": "profiles", "profiles_command": "identity", "identity_command": "show", "id": cid}))?.exit,
        0
    );
    assert_eq!(
        run(json!({"command": "profiles", "profiles_command": "identity", "identity_command": "regenerate", "id": cid}))?.exit,
        0
    );

    assert_eq!(
        run(json!({"command": "update", "update_command": "config"}))?.exit,
        0
    );
    assert_eq!(
        run(json!({
            "command": "update",
            "update_command": "config",
            "app_auto_update": "false",
            "browser_core_auto_update": "false",
            "clean_old_versions_on_update": "false",
        }))?
        .exit,
        0
    );
    assert_eq!(
        run(json!({
            "command": "update",
            "update_command": "config",
            "app_auto_update": "true",
            "browser_core_auto_update": "true",
            "clean_old_versions_on_update": "true",
        }))?
        .exit,
        0
    );

    tmp.cleanup()?;
    Ok(())
}
