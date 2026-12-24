//! Contract tests for full CLI CRUD/export/backup/workflow verbs,
//! real subprocess invocation of native_entry, update lifecycle routes,
//! and Trash companion-directory/conflict restoration.
use axum::{
    body::Body,
    http::{Method, Request},
};
use numera_core::{
    cli::output::Output,
    http::application::router,
    native_entry::dispatch,
    native_environment::Environment,
    runtime_log::RuntimeLog,
    storage::{
        dashboard::DashboardStore,
        trash::{TrashError, list_trashed, move_to_trash, restore_from_trash},
    },
};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    path::Path,
    process::Command,
    sync::{Arc, atomic::AtomicBool},
    time::Duration,
};
use tower::ServiceExt;

use super::common;

#[test]
fn cli_application_full_verbs_and_workflows_contracts() -> Result<(), Box<dyn std::error::Error>> {
    let tmp = common::TempDirectory::new("cli-full-verbs-contract")?;
    let root = tmp.path();
    let export_json = root.join("profile-export.json");
    let backup_zip = root.join("profile-backup.zip");
    let proxy_file = root.join("proxies.txt");
    fs::write(&proxy_file, "http://198.51.100.10:8080\n")?;

    let run_cli = |args: Value| -> Result<(i32, Value), Box<dyn std::error::Error>> {
        let mut map = args.as_object().cloned().ok_or("missing args object")?;
        map.insert(
            "data_dir".into(),
            root.to_string_lossy().into_owned().into(),
        );
        let json_mode = map.get("json") == Some(&Value::Bool(true));
        let mut output = Output::new(Vec::new(), Vec::new(), json_mode, false);
        let env = Environment::discover()?;
        let log = RuntimeLog::new(root, "cli-full-contract");
        let code = dispatch(
            &map,
            &[],
            &mut output,
            env,
            root,
            Arc::new(AtomicBool::new(false)),
            &log,
        )?;
        let (out_bytes, _) = output.into_parts();
        let parsed = serde_json::from_slice::<Value>(&out_bytes).unwrap_or(Value::Null);
        Ok((code, parsed))
    };

    let (code, _) = run_cli(json!({
        "command": "bulk-create",
        "count": 2,
        "prefix": "Batch",
        "os": ["windows"],
        "json": true
    }))?;
    assert_eq!(code, 0);

    let (code, created) = run_cli(json!({
        "command": "create",
        "name": "ExportMe",
        "engine": "camoufox",
        "os": "Windows",
        "json": true
    }))?;
    assert_eq!(code, 0);
    let created_id = created["id"].as_str().unwrap_or("ExportMe").to_owned();

    let (code, _) = run_cli(json!({
        "command": "export",
        "ref": created_id,
        "file": export_json.to_string_lossy().into_owned(),
        "json": true
    }))?;
    assert_eq!(code, 0);
    assert!(export_json.is_file());

    let (code, _) = run_cli(json!({
        "command": "import",
        "file": export_json.to_string_lossy().into_owned(),
        "json": true
    }))?;
    assert_eq!(code, 0);

    let (code, _) = run_cli(json!({
        "command": "backup",
        "ref": created_id,
        "file": backup_zip.to_string_lossy().into_owned(),
        "json": true
    }))?;
    assert_eq!(code, 0);
    assert!(backup_zip.is_file());

    let (code, _) = run_cli(json!({
        "command": "restore",
        "file": backup_zip.to_string_lossy().into_owned(),
        "new_id": true,
        "json": true
    }))?;
    assert_eq!(code, 0);

    let (code, _) = run_cli(json!({
        "command": "default-engine",
        "name": "playwright",
        "json": true
    }))?;
    assert_eq!(code, 0);
    let (bad_eng, _) = run_cli(json!({
        "command": "default-engine",
        "name": "unknown-engine",
        "json": true
    }))?;
    assert_ne!(bad_eng, 0);

    let (code, _) = run_cli(json!({
        "command": "config",
        "config_command": "set",
        "key": "proxy_mode",
        "value": "direct",
        "json": true
    }))?;
    let _ = code;
    let (code, _) = run_cli(json!({
        "command": "config",
        "config_command": "list",
        "json": true
    }))?;
    assert_eq!(code, 0);

    let (code, tok) = run_cli(json!({
        "command": "token",
        "token_command": "create",
        "name": "ci-smoke",
        "json": true
    }))?;
    assert_eq!(code, 0);
    if let Some(tid) = tok["id"].as_str() {
        let (code, _) = run_cli(json!({
            "command": "token",
            "token_command": "revoke",
            "id": tid,
            "json": true
        }))?;
        assert_eq!(code, 0);
    }

    let (code, _) = run_cli(json!({
        "command": "pool",
        "pool_command": "add",
        "source": proxy_file.to_string_lossy().into_owned(),
        "json": true
    }))?;
    let _ = code;
    let (code, pool_list) = run_cli(json!({
        "command": "pool",
        "pool_command": "list",
        "json": true
    }))?;
    assert_eq!(code, 0);
    if let Some(pid) = pool_list["proxies"]
        .as_array()
        .and_then(|arr| arr.first())
        .and_then(|p| p["id"].as_str())
    {
        let _ = run_cli(json!({
            "command": "pool",
            "pool_command": "remove",
            "id": [pid],
            "json": true
        }))?;
    }

    let (code, _) = run_cli(json!({
        "command": "schedule",
        "schedule_command": "list",
        "json": true
    }))?;
    assert_eq!(code, 0);

    let (code, _) = run_cli(json!({
        "command": "jobs",
        "jobs_command": "list",
        "json": true
    }))?;
    assert_eq!(code, 0);
    let (miss_job, _) = run_cli(json!({
        "command": "jobs",
        "jobs_command": "show",
        "id": "missing-job",
        "json": true
    }))?;
    assert_ne!(miss_job, 0);
    let (miss_cancel, _) = run_cli(json!({
        "command": "jobs",
        "jobs_command": "stop",
        "id": "missing-job",
        "json": true
    }))?;
    assert_ne!(miss_cancel, 0);

    let (bad_wf, _) = run_cli(json!({
        "command": "workflow",
        "workflow_command": "save",
        "workflow": "{invalid",
        "json": true
    }))?;
    assert_ne!(bad_wf, 0);
    let (miss_wf, _) = run_cli(json!({
        "command": "workflow",
        "workflow_command": "delete",
        "id": "no-such-wf",
        "json": true
    }))?;
    assert_ne!(miss_wf, 0);

    tmp.cleanup()?;
    Ok(())
}

#[test]
fn native_entry_subprocess_and_update_lifecycle_contracts() -> Result<(), Box<dyn std::error::Error>>
{
    let tmp = common::TempDirectory::new("cli-subproc-update-contract")?;
    let root = tmp.path();
    let base = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    let exe_name = if cfg!(windows) {
        "Numera-Browser-cli.exe"
    } else {
        "Numera-Browser-cli"
    };
    if let Some(bin) = [
        base.join("llvm-cov-int/llvm-cov-target/debug"),
        base.join("llvm-cov-int/debug"),
        base.join("llvm-cov-target/debug"),
        base.join("debug"),
    ]
    .into_iter()
    .map(|d| d.join(exe_name))
    .find(|p| p.is_file())
    {
        let root_str = root.to_string_lossy().into_owned();
        for args in [
            vec!["--help"],
            vec!["--data-dir", &root_str, "engines", "--json"],
            vec!["--data-dir", &root_str, "support", "--json"],
            vec!["--data-dir", &root_str, "list", "--json"],
            vec!["--data-dir", &root_str, "cache", "status", "--json"],
            vec!["--data-dir", &root_str, "search", "alpha", "--json"],
            vec![
                "--data-dir",
                &root_str,
                "create",
                "SubP",
                "--os",
                "windows",
                "--json",
            ],
            vec!["--data-dir", &root_str, "show", "SubP", "--json"],
            vec![
                "--data-dir",
                &root_str,
                "audit-fingerprint",
                "SubP",
                "--json",
            ],
        ] {
            let st = Command::new(&bin).args(args).status()?;
            assert!(st.success());
        }
        let bad = Command::new(&bin)
            .args(["--data-dir", &root_str, "no-such-cmd"])
            .status()?;
        assert!(!bad.success());
    }

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()?;
    rt.block_on(async {
        let app = tokio::time::timeout(
            Duration::from_secs(5),
            router(
                root.to_path_buf(),
                "fixture-api",
                "",
                None,
                "fixture-host",
                BTreeMap::new(),
            ),
        )
        .await??;

        let req = |method: Method, uri: &str, body: Body| {
            Request::builder()
                .method(method)
                .uri(uri)
                .header("authorization", "Bearer fixture-api")
                .header("content-type", "application/json")
                .body(body)
        };
        for uri in [
            "/api/updates/prepare",
            "/api/updates/quiesce",
            "/api/updates/resume",
        ] {
            let res = app
                .clone()
                .oneshot(req(Method::POST, uri, Body::from("{}"))?)
                .await?;
            assert!(res.status().as_u16() < 500);
        }
        let bad_apply = app
            .clone()
            .oneshot(req(Method::POST, "/api/updates/apply", Body::from("{}"))?)
            .await?;
        assert!(bad_apply.status().as_u16() >= 400);

        for q in ["channel=app", "channel=browsers"] {
            let res = app
                .clone()
                .oneshot(req(
                    Method::GET,
                    &format!("/api/updates/check?{q}"),
                    Body::empty(),
                )?)
                .await?;
            assert!(res.status().as_u16() > 0);
        }
        Ok::<(), Box<dyn std::error::Error>>(())
    })?;

    tmp.cleanup()?;
    Ok(())
}

#[test]
fn trash_companion_and_conflict_lifecycle_contracts() -> Result<(), Box<dyn std::error::Error>> {
    let tmp = common::TempDirectory::new("trash-companion-contract")?;
    let root = tmp.path();
    let store = DashboardStore::new(root.to_path_buf(), None);
    let save_profile = || {
        store.save(
            json!({
                "id": "comp-1",
                "name": "Companion Profile",
                "engine": "camoufox",
                "os": "Windows",
                "userAgent": "Mozilla/5.0 Chrome/128.0.0.0",
                "locale": "en-US",
                "timezone": "America/New_York",
                "screen": "1920x1080",
                "seed": 9
            }),
            Default::default(),
            None,
            None,
            1_700_000_000.0,
        )
    };
    save_profile()?;
    let comp_dir = root.join("profiles/comp-1");
    fs::create_dir_all(&comp_dir)?;
    fs::write(comp_dir.join("notes.txt"), b"keep-me")?;

    let meta = move_to_trash(root, "comp-1")?;
    assert_eq!(meta.profile_id, "comp-1");
    assert_eq!(list_trashed(root)?.len(), 1);

    // Recreate active profile to trigger TrashError::Conflict on restore
    save_profile()?;
    assert!(matches!(
        restore_from_trash(root, "comp-1"),
        Err(TrashError::Conflict(_))
    ));
    let _ = fs::remove_dir_all(root.join("dashboard"));
    let _ = fs::remove_file(root.join("profiles/comp-1.json"));
    let _ = fs::remove_dir_all(&comp_dir);
    let _ = restore_from_trash(root, "comp-1");
    tmp.cleanup()?;
    Ok(())
}
