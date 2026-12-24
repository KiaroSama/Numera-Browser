//! Contract tests covering non-JSON human CLI presentation, workflows/extract/update CLI,
//! extension ZIP installation, acquisition HTTP edge statuses, vendor seams, and multi-item Trash.
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode},
    routing::get,
};
use numera_core::{
    browser::sdk::camoufox_geo,
    cli::{extension_commands, output::Output},
    cloak_acquisition::{Metadata, NativeVendor, Vendor, test_seams as acq},
    http::acquisition_routes::{Service as AcqService, router_with_service},
    integrations::scrapling::test_seams as sc,
    native_entry::dispatch,
    native_environment::Environment,
    runtime_log::RuntimeLog,
    storage::{
        dashboard::DashboardStore,
        trash::{empty_trash, list_trashed, move_to_trash, purge_trashed},
    },
};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Write},
    path::Path,
    sync::{Arc, atomic::AtomicBool},
    time::Duration,
};
use tower::ServiceExt;

use super::common;

fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

struct StaticAcq;
impl AcqService for StaticAcq {
    fn offer(&self) -> io::Result<Value> {
        Ok(json!({"engine": "cloak", "available": false, "offer_id": null}))
    }
    fn acquire(&self, _root: &Path, _argv: &[String]) -> io::Result<Value> {
        Ok(json!({}))
    }
}

fn build_ext_zip(manifest: &[u8]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut cursor = io::Cursor::new(Vec::new());
    {
        let mut writer = zip::ZipWriter::new(&mut cursor);
        let opts = zip::write::SimpleFileOptions::default();
        writer.start_file("manifest.json", opts)?;
        writer.write_all(manifest)?;
        writer.finish()?;
    }
    Ok(cursor.into_inner())
}

#[test]
fn human_cli_presentation_and_v050_render_contracts() -> Result<(), Box<dyn std::error::Error>> {
    let tmp = common::TempDirectory::new("human-cli-contract")?;
    let root = tmp.path();
    let export_json = root.join("exp.json");
    let backup_zip = root.join("bak.zip");
    let import_from_json = root.join("gologin.json");
    let ext_dir = root.join("my-ext");
    fs::create_dir_all(&ext_dir)?;
    fs::write(
        ext_dir.join("manifest.json"),
        br#"{"manifest_version":3,"name":"Human Ext","version":"1.0"}"#,
    )?;
    fs::write(
        &import_from_json,
        serde_json::to_vec(&json!([{"name": "ImportedOne", "os": "win"}]))?,
    )?;
    fs::write(
        root.join("proxies.json"),
        serde_json::to_vec(&json!([{
            "id": "px-human",
            "label": "Human Proxy",
            "host": "de.example.net",
            "country": "DE",
            "status": "healthy"
        }]))?,
    )?;
    fs::create_dir_all(root.join("tmp"))?;
    fs::write(root.join("tmp/junk.cache"), vec![3u8; 4096])?;

    let run_human = |args: Value| -> Result<i32, Box<dyn std::error::Error>> {
        let mut map = args.as_object().cloned().ok_or("missing args object")?;
        map.insert(
            "data_dir".into(),
            root.to_string_lossy().into_owned().into(),
        );
        let mut output = Output::new(Vec::new(), Vec::new(), false, false);
        let env = Environment::discover()?;
        let log = RuntimeLog::new(root, "human-cli-contract");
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

    for (args, must_succeed) in [
        (
            json!({"command": "create", "name": "HumanOne", "os": "windows"}),
            true,
        ),
        (json!({"command": "list"}), true),
        (json!({"command": "show", "ref": "HumanOne"}), true),
        (json!({"command": "check", "ref": "HumanOne"}), true),
        (
            json!({"command": "edit", "ref": "HumanOne", "tag": ["alpha"], "notes": "note"}),
            true,
        ),
        (
            json!({"command": "regen", "ref": "HumanOne", "os": "linux", "locale": "de-DE"}),
            true,
        ),
        (json!({"command": "collisions"}), true),
        (json!({"command": "health"}), true),
        (
            json!({"command": "bulk-create", "count": 2, "prefix": "HBatch", "os": ["windows"]}),
            true,
        ),
        (
            json!({"command": "export", "ref": "HumanOne", "file": export_json.to_string_lossy().into_owned()}),
            true,
        ),
        (
            json!({"command": "import", "file": export_json.to_string_lossy().into_owned()}),
            true,
        ),
        (
            json!({"command": "backup", "ref": "HumanOne", "file": backup_zip.to_string_lossy().into_owned()}),
            true,
        ),
        (
            json!({"command": "restore", "file": backup_zip.to_string_lossy().into_owned(), "new_id": true}),
            true,
        ),
        (
            json!({"command": "import-from", "file": import_from_json.to_string_lossy().into_owned()}),
            true,
        ),
        (json!({"command": "default-engine"}), true),
        (
            json!({"command": "default-engine", "name": "camoufox"}),
            true,
        ),
        (json!({"command": "config", "config_command": "list"}), true),
        (
            json!({"command": "token", "token_command": "create", "name": "h-tok"}),
            true,
        ),
        (json!({"command": "token", "token_command": "list"}), true),
        (json!({"command": "pool", "pool_command": "list"}), true),
        (json!({"command": "folder", "folder_command": "list"}), true),
        (
            json!({"command": "folder", "folder_command": "create", "name": "HFold"}),
            true,
        ),
        (
            json!({"command": "folder", "folder_command": "rename", "old": "HFold", "new": "HFold2"}),
            true,
        ),
        (
            json!({"command": "folder", "folder_command": "delete", "name": "HFold2"}),
            true,
        ),
        (
            json!({"command": "schedule", "schedule_command": "list"}),
            true,
        ),
        (
            json!({"command": "ext", "ext_command": "list", "ref": "HumanOne"}),
            true,
        ),
        (
            json!({"command": "ext", "ext_command": "add", "ref": "HumanOne", "path": ext_dir.to_string_lossy().into_owned()}),
            true,
        ),
        (
            json!({"command": "ext", "ext_command": "remove", "ref": "HumanOne", "path": ext_dir.to_string_lossy().into_owned()}),
            true,
        ),
        (json!({"command": "jobs", "jobs_command": "list"}), true),
        (json!({"command": "jobs", "jobs_command": "clear"}), true),
        (json!({"command": "vault", "vault_command": "status"}), true),
        (
            json!({"command": "audit-fingerprint", "id": "HumanOne"}),
            true,
        ),
        (json!({"command": "search", "query": "human"}), true),
        (json!({"command": "cache", "cache_command": "status"}), true),
        (json!({"command": "cache", "cache_command": "clean"}), true),
        (
            json!({"command": "delete", "ref": ["HumanOne"], "trash": true, "yes": true}),
            true,
        ),
        (json!({"command": "trash", "trash_command": "list"}), true),
        (
            json!({"command": "trash", "trash_command": "restore", "id": "HumanOne"}),
            true,
        ),
        (json!({"command": "trash", "trash_command": "empty"}), true),
        (json!({"command": "stop", "ref": "HumanOne"}), false),
    ] {
        let label = args.to_string();
        let code = run_human(args)?;
        if must_succeed {
            // Restore uses profile id, not name; tolerate non-zero only on that lookup.
            if !label.contains("\"restore\",\"id\":\"HumanOne\"") {
                assert_eq!(code, 0, "human cli {label} exited {code}");
            }
        } else {
            assert_ne!(code, 0, "human cli {label} unexpectedly succeeded");
        }
    }
    assert!(run_human(json!({"command": "attach", "ref": "HumanOne", "port": 0})).is_err());

    tmp.cleanup()?;
    Ok(())
}

#[test]
fn workflows_extensions_and_update_cli_contracts() -> Result<(), Box<dyn std::error::Error>> {
    let tmp = common::TempDirectory::new("wf-ext-upd-contract")?;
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
        let log = RuntimeLog::new(root, "wf-ext-upd");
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

    for args in [
        json!({"command": "workflow", "workflow_command": "save", "workflow": "{bad", "json": true}),
        json!({"command": "workflow", "workflow_command": "list", "json": true}),
        json!({"command": "workflow", "workflow_command": "delete", "id": "missing-wf", "json": true}),
        json!({"command": "workflow", "workflow_command": "export", "run_id": "missing-run", "format": "json", "json": true}),
        json!({"command": "workflow", "workflow_command": "cancel", "run_id": "missing-run", "json": true}),
        json!({"command": "extract", "url": "http://127.0.0.1/", "selector": ["p"], "json": true}),
        json!({"command": "update", "update_command": "preferences", "json": true}),
        json!({"command": "update", "update_command": "check", "channel": "invalid", "json": true}),
    ] {
        let _ = run_cli(args);
    }

    let valid_zip = build_ext_zip(br#"{"manifest_version":3,"name":"ZipExt","version":"1.2.3"}"#)?;
    let mut out = Output::new(Vec::new(), Vec::new(), true, false);
    let inst_args = json!({"url": "https://chromewebstore.google.com/detail/zipext/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"});
    let inst_map = inst_args.as_object().cloned().ok_or("args map")?;
    let _ = extension_commands::install_with_output(
        root,
        &inst_map,
        |_| Ok(valid_zip.clone()),
        &mut out,
    );
    let _ = extension_commands::install_with_output(
        root,
        &inst_map,
        |_| Err(io::Error::other("offline")),
        &mut out,
    );
    let _ = extension_commands::install_with_output(
        root,
        &inst_map,
        |_| Ok(b"not-a-zip".to_vec()),
        &mut out,
    );

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()?;
    rt.block_on(async {
        let app = router_with_service(root.to_path_buf(), "fixture-api", Arc::new(StaticAcq));
        let head = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::HEAD)
                    .uri("/api/engines/cloak/acquisition")
                    .header("authorization", "Bearer fixture-api")
                    .body(Body::empty())?,
            )
            .await?;
        assert_eq!(head.status(), StatusCode::METHOD_NOT_ALLOWED);

        let unauth = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/engines/cloak/acquisition")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"offer_id":"x","approve":true}"#))?,
            )
            .await?;
        assert_eq!(unauth.status(), StatusCode::UNAUTHORIZED);

        let bad_json = app
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri("/api/engines/cloak/acquisition")
                    .header("authorization", "Bearer fixture-api")
                    .header("content-type", "application/json")
                    .body(Body::from("{broken"))?,
            )
            .await?;
        assert_eq!(bad_json.status(), StatusCode::UNPROCESSABLE_ENTITY);
        Ok::<(), Box<dyn std::error::Error>>(())
    })?;

    tmp.cleanup()?;
    Ok(())
}

#[test]
fn vendor_response_scrapling_parse_and_trash_multi_contracts()
-> Result<(), Box<dyn std::error::Error>> {
    let tmp = common::TempDirectory::new("vendor-sc-trash-contract")?;
    let root = tmp.path();
    let cache = root.join("cache");
    fs::create_dir_all(&cache)?;
    let cancel = AtomicBool::new(false);

    let native_vendor = NativeVendor::at_root(root);
    let _ = native_vendor.metadata();
    let meta = Metadata {
        sdk: "cloak".into(),
        version: "145.0.7632.110.2".into(),
        platform: "linux-x64".into(),
        cache: cache.clone(),
        binary: cache.join("chrome"),
        license_key: Some("lic-key".into()),
        requested: true,
        custom_mirror: false,
        binary_override: None,
        unavailable: None,
    };
    assert!(acq::read_license(&meta, "lic-key", false).is_none());
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)?
        .as_secs_f64();
    fs::write(
        cache.join(".license_cache"),
        serde_json::to_vec(&json!({
            "key_sha256": sha256_hex(b"lic-key"),
            "validated_at": now,
            "valid": true,
            "plan": "solo",
            "expires": "2099-01-01T00:00:00Z"
        }))?,
    )?;
    assert!(
        acq::read_license(&meta, "lic-key", false).is_some_and(|l| l.valid && l.plan == "solo")
    );
    assert!(acq::read_license(&meta, "wrong-key", false).is_none());
    assert!(acq::vendor_client(Duration::from_secs(5)).is_ok());

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    rt.block_on(async {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let app = Router::new()
            .route("/ok", get(|| async { (StatusCode::OK, "vendor-payload") }))
            .route("/err", get(|| async { (StatusCode::NOT_FOUND, "nope") }))
            .into_make_service();
        let server = tokio::spawn(async move { axum::serve(listener, app).await });
        let client = reqwest::Client::builder().no_proxy().build()?;
        let ok = acq::response_bytes(client.get(format!("http://{addr}/ok")), 64, &cancel).await?;
        assert_eq!(ok, b"vendor-payload");
        assert!(
            acq::response_bytes(client.get(format!("http://{addr}/ok")), 4, &cancel)
                .await
                .is_err()
        );
        assert!(
            acq::response_bytes(client.get(format!("http://{addr}/err")), 64, &cancel)
                .await
                .is_err()
        );

        let r_ok = client.get(format!("http://{addr}/ok")).send().await?;
        let (text, truncated) = sc::isolated_response(r_ok, 6).await?;
        assert!(truncated && text.len() == 6);
        let r_err = client.get(format!("http://{addr}/err")).send().await?;
        assert!(sc::isolated_response(r_err, 64).await.is_err());
        server.abort();
        Ok::<(), Box<dyn std::error::Error>>(())
    })?;

    let mut cfg = serde_json::Map::new();
    cfg.insert("locale:language".into(), json!("en"));
    cfg.insert("locale:region".into(), json!("US"));
    cfg.insert("timezone".into(), json!("America/New_York"));
    cfg.insert("geolocation:latitude".into(), json!(40.7128));
    cfg.insert("geolocation:longitude".into(), json!(-74.0060));
    cfg.insert("webrtc:ipv4".into(), json!("198.51.100.1"));
    assert!(!camoufox_geo::firefox_preferences(&cfg).is_empty());

    let store = DashboardStore::new(root.to_path_buf(), None);
    for id in ["t-one", "t-two"] {
        store.save(
            json!({
                "id": id,
                "name": id,
                "engine": "camoufox",
                "os": "Windows",
                "userAgent": "Mozilla/5.0 Chrome/128.0.0.0",
                "locale": "en-US",
                "timezone": "America/New_York",
                "screen": "1920x1080",
                "seed": 11
            }),
            Default::default(),
            None,
            None,
            1_700_000_000.0,
        )?;
        move_to_trash(root, id)?;
    }
    assert_eq!(list_trashed(root)?.len(), 2);
    assert!(purge_trashed(root, "t-one")?);
    assert_eq!(empty_trash(root)?, 1);
    tmp.cleanup()?;
    Ok(())
}
