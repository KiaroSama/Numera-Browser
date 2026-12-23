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

mod common;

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
