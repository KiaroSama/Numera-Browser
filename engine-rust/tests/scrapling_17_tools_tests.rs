//! Load-bearing tests for the exact 17 D4Vinci/Scrapling v0.5.4 tools across CLI, HTTP, and MCP.
use axum::{
    body::{Body, to_bytes},
    http::{Request, StatusCode},
};
use numera_core::{
    cli,
    integrations::scrapling_tools::{self, TOOL_COUNT, TOOLS, ToolCategory},
    mcp_command,
};
use serde_json::{Map, Value, json};
use std::path::Path;
use tower::ServiceExt;

mod common;

const EXACT_17_TOOLS: [(&str, ToolCategory, &[&str]); 17] = [
    ("make_request", ToolCategory::OneShot, &["url"]),
    ("browser_fetch_once", ToolCategory::OneShot, &["url"]),
    ("browser_open", ToolCategory::Session, &[]),
    ("open_request_session", ToolCategory::Session, &[]),
    ("close_session", ToolCategory::Session, &["session_id"]),
    ("list_sessions", ToolCategory::Session, &[]),
    (
        "browser_save_state",
        ToolCategory::State,
        &["session_id", "path"],
    ),
    (
        "browser_load_state",
        ToolCategory::State,
        &["session_id", "path"],
    ),
    (
        "browser_fetch",
        ToolCategory::Interaction,
        &["url", "session_id"],
    ),
    (
        "session_make_request",
        ToolCategory::Interaction,
        &["url", "session_id"],
    ),
    (
        "browser_screenshot",
        ToolCategory::Interaction,
        &["session_id"],
    ),
    (
        "browser_observe",
        ToolCategory::Interaction,
        &["session_id"],
    ),
    (
        "browser_extract",
        ToolCategory::Interaction,
        &["session_id"],
    ),
    (
        "browser_actions",
        ToolCategory::Interaction,
        &["session_id", "actions"],
    ),
    (
        "browser_evaluate",
        ToolCategory::Interaction,
        &["session_id", "expression"],
    ),
    (
        "browser_network_requests",
        ToolCategory::Network,
        &["session_id"],
    ),
    (
        "browser_network_request",
        ToolCategory::Network,
        &["session_id", "request_id"],
    ),
];

#[test]
fn registry_matches_exact_17_scrapling_v054_tools_and_schemas() {
    assert_eq!(TOOL_COUNT, 17);
    assert_eq!(TOOLS.len(), 17);
    for ((name, category, required), spec) in EXACT_17_TOOLS.iter().zip(TOOLS.iter()) {
        assert_eq!(spec.name, *name);
        assert_eq!(spec.category, *category);
        assert_eq!(spec.required_fields, *required);
        let schema = scrapling_tools::input_schema(spec);
        assert_eq!(schema["type"], "object");
        assert_eq!(schema["additionalProperties"], false);
        assert_eq!(schema["required"], json!(required));
    }
    let mcp = scrapling_tools::mcp_tools();
    assert_eq!(mcp.len(), 17);
    let catalog = scrapling_tools::list_catalog(Path::new("nonexistent-scrapling-root"));
    assert_eq!(catalog["tool_count"], 17);
    assert_eq!(catalog["scrapling_version"], "0.5.4");
    assert_eq!(catalog["runtime_available"], false);
    let Some(tools) = catalog["tools"].as_array() else {
        panic!("catalog tools array missing");
    };
    for entry in tools {
        assert_eq!(entry["status"], "unavailable");
    }
}

#[test]
fn cli_parses_scrapling_tools_and_run_commands() -> Result<(), Box<dyn std::error::Error>> {
    let matches = cli::parse(["numera", "scrapling", "tools", "--json"])?;
    let mut reg = cli::registry();
    reg.build();
    let values = cli::reflection::values(&reg, &matches);
    assert_eq!(values["command"], "scrapling");
    assert_eq!(values["scrapling_command"], "tools");

    let run_matches = cli::parse([
        "numera",
        "scrapling",
        "run",
        "make_request",
        "--args",
        r#"{"url":"https://example.org"}"#,
        "--origin",
        "https://example.org",
        "--json",
    ])?;
    let run_values = cli::reflection::values(&reg, &run_matches);
    assert_eq!(run_values["command"], "scrapling");
    assert_eq!(run_values["scrapling_command"], "run");
    assert_eq!(run_values["tool"], "make_request");
    assert_eq!(run_values["origin"], "https://example.org");
    assert_eq!(run_values["args"], r#"{"url":"https://example.org"}"#);
    Ok(())
}

#[test]
fn dispatch_fails_closed_on_unknown_tool_bad_args_missing_origin_ssrf_and_missing_runtime()
-> Result<(), Box<dyn std::error::Error>> {
    let temp = common::TempDirectory::new("scrapling-17-tools")?;
    let root = temp.path();

    let unknown =
        scrapling_tools::dispatch(root, "does_not_exist", Map::new(), None, None, || false)?;
    assert!(!unknown.ok);
    assert_eq!(unknown.failure_code.as_deref(), Some("tool_not_found"));

    let bad_arg = scrapling_tools::dispatch(
        root,
        "list_sessions",
        json!({"unexpected": true})
            .as_object()
            .ok_or("bad_arg object")?
            .clone(),
        None,
        None,
        || false,
    )?;
    assert!(!bad_arg.ok);
    assert_eq!(bad_arg.failure_code.as_deref(), Some("invalid_arguments"));

    let missing_origin = scrapling_tools::dispatch(
        root,
        "make_request",
        json!({"url": "https://example.org"})
            .as_object()
            .ok_or("missing_origin object")?
            .clone(),
        None,
        None,
        || false,
    )?;
    assert!(!missing_origin.ok);
    assert_eq!(
        missing_origin.failure_code.as_deref(),
        Some("origin_denied")
    );

    let mismatched_origin = scrapling_tools::dispatch(
        root,
        "make_request",
        json!({"url": "https://other.example.org"})
            .as_object()
            .ok_or("mismatched_origin object")?
            .clone(),
        Some("https://example.org"),
        None,
        || false,
    )?;
    assert!(!mismatched_origin.ok);
    assert_eq!(
        mismatched_origin.failure_code.as_deref(),
        Some("origin_denied")
    );

    let conflicting_origin = scrapling_tools::dispatch(
        root,
        "make_request",
        json!({"url": "https://example.org", "origin": "https://evil.example"})
            .as_object()
            .ok_or("conflicting_origin object")?
            .clone(),
        Some("https://example.org"),
        None,
        || false,
    )?;
    assert!(!conflicting_origin.ok);
    assert_eq!(
        conflicting_origin.failure_code.as_deref(),
        Some("origin_denied")
    );

    for ssrf_url in [
        "http://127.0.0.1:8080/secret",
        "http://169.254.169.254/latest/meta-data/",
        "http://10.0.0.1/internal",
        "http://[::1]:8000/",
    ] {
        let origin = reqwest::Url::parse(ssrf_url)?
            .origin()
            .ascii_serialization();
        let denied = scrapling_tools::dispatch(
            root,
            "browser_fetch_once",
            json!({"url": ssrf_url})
                .as_object()
                .ok_or("ssrf object")?
                .clone(),
            Some(&origin),
            None,
            || false,
        )?;
        assert!(!denied.ok, "SSRF URL must fail closed: {ssrf_url}");
        assert_eq!(denied.failure_code.as_deref(), Some("http_policy_denied"));
    }

    let traversal = scrapling_tools::dispatch(
        root,
        "browser_save_state",
        json!({"session_id": "s1", "path": "../escape.json"})
            .as_object()
            .ok_or("traversal object")?
            .clone(),
        None,
        None,
        || false,
    )?;
    assert!(!traversal.ok);
    assert_eq!(traversal.failure_code.as_deref(), Some("invalid_arguments"));

    let bad_cdp = scrapling_tools::dispatch(
        root,
        "browser_open",
        json!({"cdp_url": "ws://evil.example:9222/devtools/browser/abc"})
            .as_object()
            .ok_or("bad_cdp object")?
            .clone(),
        None,
        None,
        || false,
    )?;
    assert!(!bad_cdp.ok);
    assert_eq!(bad_cdp.failure_code.as_deref(), Some("invalid_arguments"));

    let missing_runtime =
        scrapling_tools::dispatch(root, "list_sessions", Map::new(), None, None, || false)?;
    assert!(!missing_runtime.ok);
    assert_eq!(missing_runtime.status, "unavailable");
    assert_eq!(
        missing_runtime.failure_code.as_deref(),
        Some("runtime_invalid")
    );

    temp.cleanup()?;
    Ok(())
}

#[test]
fn http_and_mcp_routes_expose_all_17_tools_and_fail_closed()
-> Result<(), Box<dyn std::error::Error>> {
    let temp = common::TempDirectory::new("scrapling-17-http-mcp")?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async {
        let app = numera_core::http::application::router(
            temp.path().to_path_buf(),
            "test-token",
            "",
            None,
            "fixture-host",
            Default::default(),
        )
        .await?;
        let req = |method, uri, body: Option<Value>| {
            let mut builder = Request::builder()
                .method(method)
                .uri(uri)
                .header("authorization", "Bearer test-token")
                .header("content-type", "application/json");
            if body.is_none() {
                builder = builder.header("content-length", "0");
            }
            builder.body(Body::from(body.map_or_else(String::new, |v| v.to_string())))
        };

        let list_res = app
            .clone()
            .oneshot(req("GET", "/api/scrapling/tools", None)?)
            .await?;
        assert_eq!(list_res.status(), StatusCode::OK);
        let list_json: Value =
            serde_json::from_slice(&to_bytes(list_res.into_body(), 65536).await?)?;
        assert_eq!(list_json["tool_count"], 17);
        assert_eq!(
            list_json["tools"]
                .as_array()
                .ok_or("list tools array")?
                .len(),
            17
        );

        let unknown_res = app
            .clone()
            .oneshot(req("POST", "/api/scrapling/tools/nope", Some(json!({})))?)
            .await?;
        assert_eq!(unknown_res.status(), StatusCode::NOT_FOUND);
        assert_eq!(
            unknown_res
                .headers()
                .get("cache-control")
                .and_then(|v| v.to_str().ok()),
            Some("no-store")
        );

        let missing_origin_res = app
            .clone()
            .oneshot(req(
                "POST",
                "/api/scrapling/tools/make_request",
                Some(json!({"url": "https://example.org"})),
            )?)
            .await?;
        assert_eq!(missing_origin_res.status(), StatusCode::FORBIDDEN);

        let missing_runtime_res = app
            .clone()
            .oneshot(req(
                "POST",
                "/api/scrapling/tools/list_sessions",
                Some(json!({})),
            )?)
            .await?;
        assert_eq!(
            missing_runtime_res.status(),
            StatusCode::SERVICE_UNAVAILABLE
        );

        let mcp_list = app
            .clone()
            .oneshot(req(
                "POST",
                "/api/mcp",
                Some(json!({"jsonrpc":"2.0","id":1,"method":"tools/list"})),
            )?)
            .await?;
        let mcp_list_json: Value =
            serde_json::from_slice(&to_bytes(mcp_list.into_body(), 262144).await?)?;
        let mcp_names: Vec<&str> = mcp_list_json["result"]["tools"]
            .as_array()
            .ok_or("http mcp tools array")?
            .iter()
            .filter_map(|t| t["name"].as_str())
            .collect();
        for (name, _, _) in EXACT_17_TOOLS {
            assert!(mcp_names.contains(&name), "HTTP MCP missing {name}");
        }

        let mcp_detach = app
            .clone()
            .oneshot(req(
                "POST",
                "/api/mcp",
                Some(json!({
                    "jsonrpc":"2.0","id":2,"method":"tools/call",
                    "params":{"name":"list_sessions","arguments":{"detach":true}}
                })),
            )?)
            .await?;
        let mcp_detach_json: Value =
            serde_json::from_slice(&to_bytes(mcp_detach.into_body(), 65536).await?)?;
        assert_eq!(mcp_detach_json["result"]["isError"], true);

        let mcp_call = app
            .oneshot(req(
                "POST",
                "/api/mcp",
                Some(json!({
                    "jsonrpc":"2.0","id":3,"method":"tools/call",
                    "params":{"name":"list_sessions","arguments":{}}
                })),
            )?)
            .await?;
        let mcp_call_json: Value =
            serde_json::from_slice(&to_bytes(mcp_call.into_body(), 65536).await?)?;
        assert_eq!(mcp_call_json["result"]["isError"], true);
        assert_eq!(
            mcp_call_json["result"]["structuredContent"]["failure_code"],
            "runtime_invalid"
        );
        Ok::<_, Box<dyn std::error::Error>>(())
    })?;
    temp.cleanup()?;
    Ok(())
}

#[test]
fn stdio_mcp_command_lists_all_17_scrapling_tools_without_spawning()
-> Result<(), Box<dyn std::error::Error>> {
    let input = br#"{"jsonrpc":"2.0","id":7,"method":"tools/list"}"#.to_vec();
    let mut output = Vec::new();
    mcp_command::serve(
        Path::new("nonexistent-native-fixture"),
        None,
        None,
        &mut std::io::Cursor::new(input),
        &mut output,
    )?;
    let response: Value = serde_json::from_slice(&output)?;
    let names: Vec<&str> = response["result"]["tools"]
        .as_array()
        .ok_or("stdio mcp tools array")?
        .iter()
        .filter_map(|t| t["name"].as_str())
        .collect();
    for (name, _, _) in EXACT_17_TOOLS {
        assert!(names.contains(&name), "stdio MCP missing {name}");
    }
    Ok(())
}
