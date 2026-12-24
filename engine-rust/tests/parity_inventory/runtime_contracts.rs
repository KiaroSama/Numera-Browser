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
