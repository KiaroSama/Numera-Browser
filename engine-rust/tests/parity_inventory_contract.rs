//! Contract tests verifying v0.50.0 parity across inventory, CLI/MCP reflection, OpenAPI, and HTTP.
use axum::{
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use numera_core::{
    cli,
    http::application::router,
    parity_inventory::{PARITY_INVENTORY, validate_inventory},
    storage::dashboard::DashboardStore,
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, fs, time::Duration};
use tower::ServiceExt;

#[path = "parity_inventory/acquisition_and_scrapling.rs"]
mod acquisition_and_scrapling;
#[path = "parity_inventory/cli_workflows_and_jobs.rs"]
mod cli_workflows_and_jobs;
mod common;
#[path = "parity_inventory/domain_cli_and_camoufox.rs"]
mod domain_cli_and_camoufox;
#[path = "parity_inventory/human_cli_and_workflows.rs"]
mod human_cli_and_workflows;
#[path = "parity_inventory/runtime_contracts.rs"]
mod runtime_contracts;
#[path = "parity_inventory/smoke_and_install.rs"]
mod smoke_and_install;

#[test]
fn parity_inventory_is_valid_and_covers_v050_capabilities() {
    assert_eq!(validate_inventory(), Ok(()));
    let ids: Vec<&str> = PARITY_INVENTORY.iter().map(|e| e.id).collect();
    for required in [
        "audit-fingerprint",
        "trash-list",
        "trash-restore",
        "trash-purge",
        "trash-empty",
        "workspace-search",
        "cache-status",
        "cache-clean",
        "scrapling-status",
        "scrapling-extract",
    ] {
        assert!(ids.contains(&required), "missing parity entry {required}");
    }
}

#[test]
fn v050_cli_commands_reflect_into_mcp_tools() {
    let tools = cli::reflection::tools();
    let names: Vec<&str> = tools.iter().filter_map(|t| t["name"].as_str()).collect();
    for expected in [
        "audit_fingerprint",
        "trash_list",
        "trash_restore",
        "trash_purge",
        "trash_empty",
        "search",
        "cache_status",
        "cache_clean",
    ] {
        assert!(
            names.contains(&expected),
            "missing reflected MCP tool '{expected}'"
        );
    }
    let delete_tool = tools
        .iter()
        .find(|t| t["name"] == "delete")
        .expect("delete tool missing");
    assert_eq!(
        delete_tool["inputSchema"]["properties"]["permanent"]["type"],
        "boolean"
    );
    let extract_tool = tools
        .iter()
        .find(|t| t["name"] == "extract")
        .expect("extract tool missing");
    assert_eq!(
        extract_tool["inputSchema"]["properties"]["pierce_shadow"]["type"],
        "boolean"
    );
    assert_eq!(
        extract_tool["inputSchema"]["properties"]["load_dom"]["type"],
        "boolean"
    );
}

#[test]
fn openapi_native_declares_v050_routes_and_scrapling_054_options()
-> Result<(), Box<dyn std::error::Error>> {
    let doc: Value = serde_json::from_str(include_str!(
        "../src/http/documentation-assets/openapi-native.json"
    ))?;
    let paths = doc["paths"].as_object().ok_or("openapi paths missing")?;
    for (route, method) in [
        ("/api/profiles/{id}/audit", "post"),
        ("/api/profiles/trash", "get"),
        ("/api/profiles/{id}/restore", "post"),
        ("/api/profiles/trash/{id}", "delete"),
        ("/api/profiles/trash/empty", "post"),
        ("/api/search", "get"),
        ("/api/storage/caches", "get"),
        ("/api/storage/caches/clean", "post"),
    ] {
        assert!(
            paths.get(route).and_then(|v| v.get(method)).is_some(),
            "missing OpenAPI operation {method} {route}"
        );
    }
    let ex_props = &doc["components"]["schemas"]["NativeScraplingExtract"]["properties"];
    assert_eq!(ex_props["pierce_shadow"]["type"], "boolean");
    assert_eq!(ex_props["load_dom"]["type"], "boolean");
    let cap_props = &doc["components"]["schemas"]["NativeScraplingStatus"]["properties"]["capabilities"]
        ["properties"];
    assert_eq!(cap_props["pierce_shadow"]["type"], "boolean");
    assert_eq!(cap_props["load_dom"]["type"], "boolean");
    assert_eq!(cap_props["msgspec_no_orjson"]["type"], "boolean");
    Ok(())
}

async fn send(
    app: &axum::Router,
    method: Method,
    uri: &str,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let response = tokio::time::timeout(
        Duration::from_secs(5),
        app.clone().oneshot(
            Request::builder()
                .method(method)
                .uri(uri)
                .header("authorization", "Bearer fixture-api")
                .body(Body::empty())?,
        ),
    )
    .await??;
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 64 * 1024).await?;
    let body = serde_json::from_slice(&bytes)?;
    Ok((status, body))
}

#[test]
fn v050_http_routes_end_to_end_audit_trash_search_and_caches()
-> Result<(), Box<dyn std::error::Error>> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()?;
    runtime.block_on(async {
        let temporary = common::TempDirectory::new("v050-http-contract")?;
        let root = temporary.path();
        DashboardStore::new(root.to_path_buf(), None).save(
            json!({
                "id": "p-one",
                "name": "Alpha Profile",
                "folder": "Work",
                "tags": ["smoke"],
                "engine": "camoufox",
                "os": "Windows",
                "userAgent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/128.0.0.0 Safari/537.36",
                "locale": "en-US",
                "timezone": "America/New_York",
                "screen": "1920x1080",
                "seed": 42
            }),
            Default::default(),
            None,
            None,
            1_700_000_000.0,
        )?;
        fs::write(
            root.join("proxies.json"),
            serde_json::to_vec(&json!([{
                "id": "px-1",
                "label": "US Exit",
                "host": "us.example.net",
                "country": "US",
                "status": "healthy",
                "pass": "super-secret-password"
            }]))?,
        )?;
        fs::create_dir_all(root.join("tmp"))?;
        fs::write(root.join("tmp/junk.bin"), vec![1u8; 2048])?;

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

        // 1. Audit (200 for existing, 404 for missing)
        let (st, report) = send(&app, Method::POST, "/api/profiles/p-one/audit").await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(report["profile_id"], "p-one");
        let (st_missing, _) = send(&app, Method::POST, "/api/profiles/absent/audit").await?;
        assert_eq!(st_missing, StatusCode::NOT_FOUND);

        // 2. Search (matches safe fields, never leaks secret)
        let (st, found) = send(&app, Method::GET, "/api/search?q=alpha").await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(found["profiles"].as_array().map(Vec::len), Some(1));
        let (st, secret_search) =
            send(&app, Method::GET, "/api/search?q=super-secret-password").await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(secret_search["total_hits"], 0);

        // 3. Soft-delete -> Trash list -> Restore -> Purge / Empty
        let (st, del_body) =
            send(&app, Method::DELETE, "/api/profiles/p-one?permanent=false").await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(del_body["trashed"], true);
        let (st, trash_items) = send(&app, Method::GET, "/api/profiles/trash").await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(trash_items.as_array().map(Vec::len), Some(1));
        let (st, restored) = send(&app, Method::POST, "/api/profiles/p-one/restore").await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(restored["profile_id"], "p-one");
        let (st_missing_restore, _) =
            send(&app, Method::POST, "/api/profiles/p-one/restore").await?;
        assert_eq!(st_missing_restore, StatusCode::NOT_FOUND);
        let (st, _) = send(&app, Method::DELETE, "/api/profiles/p-one?permanent=false").await?;
        assert_eq!(st, StatusCode::OK);
        let (st, purged) = send(&app, Method::DELETE, "/api/profiles/trash/p-one").await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(purged["deleted"], true);
        let (st, emptied) = send(&app, Method::POST, "/api/profiles/trash/empty").await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(emptied["removed"], 0);

        // 4. Stale cache status & clean
        let (st, inv) = send(&app, Method::GET, "/api/storage/caches").await?;
        assert_eq!(st, StatusCode::OK);
        assert!(inv["total_reclaimable_bytes"].as_u64().unwrap_or(0) >= 2048);
        let (st, cleaned) = send(&app, Method::POST, "/api/storage/caches/clean").await?;
        assert_eq!(st, StatusCode::OK);
        assert!(cleaned["freed_bytes"].as_u64().unwrap_or(0) >= 2048);

        temporary.cleanup()?;
        Ok(())
    })
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

fn synthetic_pe(opt_magic: u16, code_flags: u32, overlap: bool, cert_align: u32) -> Vec<u8> {
    let pe_off: usize = 64;
    let opt_size: usize = 240;
    let dirs_off: usize = if opt_magic == 0x20b { 112 } else { 96 };
    let headers: usize = 512;
    let sec0_start: usize = 512;
    let sec0_size: usize = 64;
    let sec1_start: usize = if overlap { 544 } else { 576 };
    let sec1_size: usize = 64;
    let cert_off: usize = 640 + usize::from(cert_align != 0) * 3;
    let cert_size: usize = 16;
    let mut buf = vec![0u8; cert_off + cert_size];
    buf[0..2].copy_from_slice(b"MZ");
    buf[0x3c..0x40].copy_from_slice(&(pe_off as u32).to_le_bytes());
    buf[pe_off..pe_off + 4].copy_from_slice(b"PE\0\0");
    buf[pe_off + 6..pe_off + 8].copy_from_slice(&2u16.to_le_bytes());
    buf[pe_off + 20..pe_off + 22].copy_from_slice(&(opt_size as u16).to_le_bytes());
    buf[pe_off + 22..pe_off + 24].copy_from_slice(&0x0002u16.to_le_bytes());
    let opt = pe_off + 24;
    buf[opt..opt + 2].copy_from_slice(&opt_magic.to_le_bytes());
    buf[opt + 60..opt + 64].copy_from_slice(&(headers as u32).to_le_bytes());
    buf[opt + dirs_off - 4..opt + dirs_off].copy_from_slice(&16u32.to_le_bytes());
    buf[opt + dirs_off + 32..opt + dirs_off + 36].copy_from_slice(&(cert_off as u32).to_le_bytes());
    buf[opt + dirs_off + 36..opt + dirs_off + 40]
        .copy_from_slice(&(cert_size as u32).to_le_bytes());
    let tbl = opt + opt_size;
    buf[tbl + 16..tbl + 20].copy_from_slice(&(sec0_size as u32).to_le_bytes());
    buf[tbl + 20..tbl + 24].copy_from_slice(&(sec0_start as u32).to_le_bytes());
    buf[tbl + 36..tbl + 40].copy_from_slice(&code_flags.to_le_bytes());
    let tbl1 = tbl + 40;
    buf[tbl1 + 16..tbl1 + 20].copy_from_slice(&(sec1_size as u32).to_le_bytes());
    buf[tbl1 + 20..tbl1 + 24].copy_from_slice(&(sec1_start as u32).to_le_bytes());
    buf[tbl1 + 36..tbl1 + 40].copy_from_slice(&0x4000_0040u32.to_le_bytes());
    buf
}

#[test]
fn installation_verify_and_health_contracts() -> Result<(), Box<dyn std::error::Error>> {
    use numera_core::installation::{health, verify};
    let tmp = common::TempDirectory::new("install-verify-contract")?;
    let root = tmp.path();
    assert!(verify(root).is_err());

    let app_bin = root.join("app.bin");
    let data = b"numera-fixture";
    fs::write(&app_bin, data)?;
    let digest = sha256_hex(data);
    let write_files = |v: Value| -> Result<(), Box<dyn std::error::Error>> {
        fs::write(root.join("FILES.json"), serde_json::to_vec(&v)?)?;
        Ok(())
    };
    write_files(json!({"schema": 2, "signing": "unsigned", "files": []}))?;
    assert!(verify(root).is_err());
    write_files(json!({
        "schema": 1,
        "signing": "unsigned",
        "files": [{"path": "../escape", "size": data.len(), "sha256": digest}]
    }))?;
    assert!(verify(root).is_err());
    write_files(json!({
        "schema": 1,
        "signing": "unsigned",
        "files": [{"path": "app.bin", "size": data.len(), "sha256": digest.to_ascii_uppercase()}]
    }))?;
    assert!(verify(root).is_err());
    write_files(json!({
        "schema": 1,
        "signing": "unsigned",
        "files": [{"path": "app.bin", "size": data.len() + 1, "sha256": digest}]
    }))?;
    assert!(verify(root).is_err());
    write_files(json!({
        "schema": 1,
        "signing": "unsigned",
        "files": [{"path": "app.bin", "size": data.len(), "sha256": "0".repeat(64)}]
    }))?;
    assert!(verify(root).is_err());
    write_files(json!({
        "schema": 1,
        "signing": "unsigned",
        "files": [{"path": "app.bin", "size": data.len(), "sha256": digest}]
    }))?;
    fs::write(root.join("extra.bin"), b"x")?;
    assert!(verify(root).is_err());
    fs::remove_file(root.join("extra.bin"))?;
    verify(root)?;

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    rt.block_on(async {
        for bad in [
            "https://127.0.0.1:80/api/health",
            "http://example.com/api/health",
            "http://u:p@127.0.0.1:80/api/health",
            "http://127.0.0.1:80/other",
            "http://127.0.0.1:80/api/health?a=1",
        ] {
            assert!(health(bad, "").await.is_err());
        }
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let addr = listener.local_addr()?;
        let body = json!({"ok": true, "version": env!("CARGO_PKG_VERSION")}).to_string();
        let app = axum::Router::new()
            .route(
                "/api/health",
                axum::routing::get({
                    let body = body.clone();
                    move || {
                        let body = body.clone();
                        async move { (StatusCode::OK, body) }
                    }
                }),
            )
            .into_make_service();
        let server = tokio::spawn(async move { axum::serve(listener, app).await });
        health(&format!("http://{addr}/api/health"), "tok").await?;
        server.abort();

        let bad_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
        let bad_addr = bad_listener.local_addr()?;
        let bad_app = axum::Router::new()
            .route(
                "/api/health",
                axum::routing::get(|| async { (StatusCode::SERVICE_UNAVAILABLE, "{}") }),
            )
            .into_make_service();
        let bad_server = tokio::spawn(async move { axum::serve(bad_listener, bad_app).await });
        assert!(
            health(&format!("http://{bad_addr}/api/health"), "")
                .await
                .is_err()
        );
        bad_server.abort();
        Ok::<(), Box<dyn std::error::Error>>(())
    })?;
    tmp.cleanup()?;
    Ok(())
}

#[test]
fn native_windows_sign_and_pe_parser_contracts() -> Result<(), Box<dyn std::error::Error>> {
    use numera_core::native_windows_sign::{digest_control_offset, sign, verify};
    let tmp = common::TempDirectory::new("pe-sign-contract")?;
    let p = tmp.path().join("sample.exe");
    let valid_fp = "a".repeat(64);
    assert!(sign(tmp.path(), b"pfx", "pw", "bad", "0.50.0").is_err());
    assert!(sign(tmp.path(), b"", "pw", &valid_fp, "0.50.0").is_err());
    assert!(sign(tmp.path(), b"pfx", "p\0w", &valid_fp, "0.50.0").is_err());
    assert!(sign(tmp.path(), b"pfx", "pw", &valid_fp, "0.50").is_err());
    assert!(verify(&p, "short").is_err());
    #[cfg(not(windows))]
    {
        assert_eq!(
            sign(tmp.path(), b"pfx", "pw", &valid_fp, "0.50.0")
                .expect_err("sign should be unsupported off Windows")
                .kind(),
            std::io::ErrorKind::Unsupported
        );
        assert_eq!(
            verify(&p, &valid_fp)
                .expect_err("verify should be unsupported off Windows")
                .kind(),
            std::io::ErrorKind::Unsupported
        );
    }

    assert!(digest_control_offset(tmp.path()).is_err());
    fs::write(&p, b"not-a-pe")?;
    assert!(digest_control_offset(&p).is_err());
    let mut bad_mz = vec![0u8; 64];
    bad_mz[0..2].copy_from_slice(b"XX");
    fs::write(&p, bad_mz)?;
    assert!(digest_control_offset(&p).is_err());
    let mut bad_pe = vec![0u8; 128];
    bad_pe[0..2].copy_from_slice(b"MZ");
    bad_pe[0x3c..0x40].copy_from_slice(&32u32.to_le_bytes());
    fs::write(&p, bad_pe)?;
    assert!(digest_control_offset(&p).is_err());
    fs::write(&p, synthetic_pe(0x999, 0x2000_0020, false, 0))?;
    assert!(digest_control_offset(&p).is_err());
    fs::write(&p, synthetic_pe(0x20b, 0x2000_0020, true, 0))?;
    assert!(digest_control_offset(&p).is_err());
    fs::write(&p, synthetic_pe(0x20b, 0x2000_0020, false, 1))?;
    assert!(digest_control_offset(&p).is_err());
    fs::write(&p, synthetic_pe(0x20b, 0x4000_0040, false, 0))?;
    assert!(digest_control_offset(&p).is_err());
    fs::write(&p, synthetic_pe(0x20b, 0x2000_0020, false, 0))?;
    assert_eq!(digest_control_offset(&p)?, 512);
    fs::write(&p, synthetic_pe(0x10b, 0x2000_0020, false, 0))?;
    assert_eq!(digest_control_offset(&p)?, 512);
    tmp.cleanup()?;
    Ok(())
}

#[derive(Default)]
struct MockMemoryBackend {
    members_seq: Vec<Vec<u32>>,
    members_idx: usize,
    peaks: Vec<u64>,
    peak_idx: usize,
    ticks: Vec<u64>,
    tick_idx: usize,
    closed: Vec<u32>,
    fail_observe: bool,
    missing_pid: Option<u32>,
}

impl MockMemoryBackend {
    fn new(members_seq: Vec<Vec<u32>>, peaks: Vec<u64>, ticks: Vec<u64>) -> Self {
        Self {
            members_seq,
            peaks,
            ticks,
            ..Self::default()
        }
    }
}

impl numera_core::ownership::memory::Backend for MockMemoryBackend {
    type Process = u32;
    fn members(&mut self) -> std::io::Result<Vec<u32>> {
        let out = self.members_seq[self.members_idx.min(self.members_seq.len() - 1)].clone();
        self.members_idx += 1;
        Ok(out)
    }
    fn open(&mut self, pid: u32) -> std::io::Result<Option<u32>> {
        Ok((self.missing_pid != Some(pid)).then_some(pid))
    }
    fn observe(
        &mut self,
        _process: &u32,
        pid: u32,
    ) -> std::io::Result<Option<numera_core::ownership::memory::Row>> {
        if self.fail_observe {
            return Err(std::io::Error::other("mock observe failure"));
        }
        Ok(Some(numera_core::ownership::memory::Row {
            pid,
            birth: u64::from(pid) * 10,
            counters: BTreeMap::from([("rss_bytes".into(), 4096)]),
        }))
    }
    fn close(&mut self, process: u32) -> std::io::Result<()> {
        self.closed.push(process);
        Ok(())
    }
    fn peak(&mut self) -> std::io::Result<u64> {
        let out = self.peaks[self.peak_idx.min(self.peaks.len() - 1)];
        self.peak_idx += 1;
        Ok(out)
    }
    fn ticks(&mut self) -> std::io::Result<u64> {
        let out = self.ticks[self.tick_idx.min(self.ticks.len() - 1)];
        self.tick_idx += 1;
        Ok(out)
    }
}

#[test]
fn ownership_memory_contracts() -> Result<(), Box<dyn std::error::Error>> {
    use numera_core::ownership::memory::{
        accounting_from_bytes, members_from_buffer, monotonic_ticks, observe, observe_joint,
    };
    let t0 = monotonic_ticks()?;
    let t1 = monotonic_ticks()?;
    assert!(t1 >= t0);

    assert!(accounting_from_bytes(&[0u8; 40], 40).is_err());
    let mut acct = [0u8; 96];
    acct[36..40].copy_from_slice(&3u32.to_le_bytes());
    acct[40..44].copy_from_slice(&4u32.to_le_bytes());
    assert!(accounting_from_bytes(&acct, 96).is_err());
    acct[40..44].copy_from_slice(&2u32.to_le_bytes());
    acct[44..48].copy_from_slice(&1u32.to_le_bytes());
    let parsed = accounting_from_bytes(&acct, 96)?;
    assert_eq!(parsed.active, 2);
    assert_eq!(parsed.counters["processes"], 3);

    assert!(members_from_buffer(&[0u8; 16], 16, 3).is_err());
    let mut m4 = vec![0u8; 16];
    m4[0..4].copy_from_slice(&2u32.to_le_bytes());
    m4[4..8].copy_from_slice(&2u32.to_le_bytes());
    m4[8..12].copy_from_slice(&11u32.to_le_bytes());
    m4[12..16].copy_from_slice(&22u32.to_le_bytes());
    assert_eq!(members_from_buffer(&m4, 16, 4)?, vec![11, 22]);
    let mut m8 = vec![0u8; 16];
    m8[0..4].copy_from_slice(&1u32.to_le_bytes());
    m8[4..8].copy_from_slice(&1u32.to_le_bytes());
    m8[8..16].copy_from_slice(&77u64.to_le_bytes());
    assert_eq!(members_from_buffer(&m8, 16, 8)?, vec![77]);
    m4[12..16].copy_from_slice(&11u32.to_le_bytes());
    assert!(members_from_buffer(&m4, 16, 4).is_err());
    m4[4..8].copy_from_slice(&1u32.to_le_bytes());
    assert_eq!(
        members_from_buffer(&m4, 12, 4)
            .expect_err("incomplete members should return WouldBlock")
            .kind(),
        std::io::ErrorKind::WouldBlock
    );

    assert!(
        observe(&mut MockMemoryBackend::new(
            vec![vec![0]],
            vec![10],
            vec![1]
        ))
        .is_err()
    );

    let mut b = MockMemoryBackend::new(vec![vec![9, 4, 7]], vec![100, 120], vec![10, 20]);
    b.missing_pid = Some(4);
    let snap = observe(&mut b)?;
    assert_eq!((snap.missing, snap.rows.len(), snap.rows[0].pid), (1, 2, 7));
    assert_eq!(b.closed, vec![9, 7]);

    let mut failing = MockMemoryBackend::new(vec![vec![5]], vec![1], vec![1]);
    failing.fail_observe = true;
    assert_eq!(observe(&mut failing)?.missing, 1);
    assert_eq!(failing.closed, vec![5]);

    let mut joint =
        MockMemoryBackend::new(vec![vec![5], vec![5], vec![5, 6]], vec![10, 20], vec![5, 9]);
    let js = observe_joint(&mut joint)?;
    assert!(js.membership_changed);
    assert_eq!(js.snapshot.missing, 1);

    let mut decreasing = MockMemoryBackend::new(vec![vec![5]], vec![20, 10], vec![5, 9]);
    assert!(observe_joint(&mut decreasing).is_err());
    Ok(())
}

#[test]
fn native_password_and_cloak_manifest_contracts() -> Result<(), Box<dyn std::error::Error>> {
    use numera_core::{
        cloak_acquisition::{Metadata, verified_manifest},
        native_password::prepare,
    };
    use std::sync::{Arc, atomic::AtomicBool};

    let cancel = Arc::new(AtomicBool::new(false));
    let mut non_vault = serde_json::Map::new();
    non_vault.insert("command".into(), "list".into());
    assert_eq!(prepare(&non_vault, cancel.clone())?["command"], "list");

    let mut json_vault = serde_json::Map::new();
    json_vault.insert("command".into(), "vault".into());
    json_vault.insert("vault_command".into(), "enable".into());
    json_vault.insert("json".into(), true.into());
    assert!(prepare(&json_vault, cancel.clone()).is_ok());

    let mut detached = serde_json::Map::new();
    detached.insert("command".into(), "vault".into());
    detached.insert("vault_command".into(), "enable".into());
    detached.insert("detach".into(), true.into());
    assert!(prepare(&detached, cancel.clone()).is_ok());

    let mut present_change = serde_json::Map::new();
    present_change.insert("command".into(), "vault".into());
    present_change.insert("vault_command".into(), "change".into());
    present_change.insert("password".into(), "old".into());
    present_change.insert("new_password".into(), "new".into());
    assert_eq!(prepare(&present_change, cancel)?["new_password"], "new");

    let meta = Metadata {
        sdk: "cloak".into(),
        version: "145.0.7632.110.2".into(),
        platform: "linux-x64".into(),
        cache: std::path::PathBuf::from("cache"),
        binary: std::path::PathBuf::from("bin"),
        license_key: None,
        requested: false,
        custom_mirror: false,
        binary_override: None,
        unavailable: None,
    };
    assert!(verified_manifest(&meta, b"manifest", b"!!!invalid-base64!!!").is_err());
    assert!(verified_manifest(&meta, b"manifest", b"AAAA").is_err());
    let zero_sig = "A".repeat(86) + "==";
    assert!(verified_manifest(&meta, b"manifest", zero_sig.as_bytes()).is_err());
    Ok(())
}

#[test]
fn cli_v050_commands_and_binary_contracts() -> Result<(), Box<dyn std::error::Error>> {
    use numera_core::{
        cli::output::Output, native_entry::dispatch, native_environment::Environment,
        runtime_log::RuntimeLog,
    };
    use std::sync::{Arc, atomic::AtomicBool};

    let tmp = common::TempDirectory::new("cli-v050-contract")?;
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
        let log = RuntimeLog::new(root, "cli-contract");
        let code = dispatch(
            &map,
            &[],
            &mut output,
            env,
            root,
            Arc::new(AtomicBool::new(false)),
            &log,
        )?;
        Ok(code)
    };

    DashboardStore::new(root.to_path_buf(), None).save(
        json!({
            "id": "c-one",
            "name": "Bravo CLI Profile",
            "folder": "Work",
            "tags": ["cli"],
            "engine": "camoufox",
            "os": "Windows",
            "userAgent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/128.0.0.0 Safari/537.36",
            "locale": "en-US",
            "timezone": "America/New_York",
            "screen": "1920x1080",
            "seed": 7
        }),
        Default::default(),
        None,
        None,
        1_700_000_000.0,
    )?;
    fs::create_dir_all(root.join("tmp"))?;
    fs::write(root.join("tmp/stale.tmp"), vec![2u8; 1024])?;

    for (args, expect_zero) in [
        (
            json!({"command": "audit-fingerprint", "id": "missing-id"}),
            false,
        ),
        (json!({"command": "audit-fingerprint", "id": "c-one"}), true),
        (
            json!({"command": "audit-fingerprint", "id": "c-one", "json": true}),
            true,
        ),
        (json!({"command": "trash", "trash_command": "list"}), true),
        (
            json!({"command": "trash", "trash_command": "list", "json": true}),
            true,
        ),
        (
            json!({"command": "delete", "ref": ["missing-id"], "trash": true, "yes": true}),
            false,
        ),
        (
            json!({"command": "delete", "ref": ["c-one"], "trash": true, "yes": true}),
            true,
        ),
        (json!({"command": "trash", "trash_command": "list"}), true),
        (
            json!({"command": "trash", "trash_command": "restore", "id": "missing-id"}),
            false,
        ),
        (
            json!({"command": "trash", "trash_command": "restore", "id": "c-one"}),
            true,
        ),
        (
            json!({"command": "delete", "ref": ["c-one"], "trash": true, "yes": true}),
            true,
        ),
        (
            json!({"command": "trash", "trash_command": "purge", "id": "c-one"}),
            true,
        ),
        (json!({"command": "trash", "trash_command": "empty"}), true),
        (json!({"command": "search", "query": "bravo"}), true),
        (
            json!({"command": "search", "query": "bravo", "json": true}),
            true,
        ),
        (json!({"command": "cache", "cache_command": "status"}), true),
        (
            json!({"command": "cache", "cache_command": "status", "json": true}),
            true,
        ),
        (json!({"command": "cache", "cache_command": "clean"}), true),
        (
            json!({"command": "cache", "cache_command": "clean", "json": true}),
            true,
        ),
    ] {
        let code = run_cli(args)?;
        assert_eq!(code == 0, expect_zero);
    }

    let exe_name = if cfg!(windows) {
        "Numera-Browser-cli.exe"
    } else {
        "Numera-Browser-cli"
    };
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    if let Some(cli_bin) = [
        base.join("llvm-cov-int/llvm-cov-target/debug"),
        base.join("llvm-cov-int/debug"),
        base.join("llvm-cov-target/debug"),
        base.join("debug"),
    ]
    .into_iter()
    .map(|d| d.join(exe_name))
    .find(|p| p.is_file())
    {
        let status = std::process::Command::new(&cli_bin)
            .arg("--build-info")
            .status()?;
        assert!(status.code().is_some());
        let bad_verify = std::process::Command::new(&cli_bin)
            .arg("--verify-installation")
            .status()?;
        assert!(!bad_verify.success());
        let version = std::process::Command::new(&cli_bin)
            .arg("--version")
            .status()?;
        assert!(version.success());
    }
    tmp.cleanup()?;
    Ok(())
}
