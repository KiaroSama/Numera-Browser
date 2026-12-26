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

#[test]
fn validate_args_covers_all_17_tools_paths_cdp_and_bounds() -> Result<(), Box<dyn std::error::Error>>
{
    assert!(!scrapling_tools::is_tool("nonexistent_tool"));
    assert!(scrapling_tools::find("nonexistent_tool").is_none());
    for (name, category, _) in EXACT_17_TOOLS {
        assert!(scrapling_tools::is_tool(name));
        let spec = scrapling_tools::find(name).ok_or("missing spec")?;
        assert_eq!(spec.category.as_str(), category.as_str());
        assert_eq!(scrapling_tools::find(name).map(|s| s.name), Some(name));
        // Empty args fail whenever a tool has required fields.
        let empty = scrapling_tools::validate_args(spec, &Map::new());
        assert_eq!(empty.is_ok(), spec.required_fields.is_empty(), "{name}");
    }

    let make_req = scrapling_tools::find("make_request").ok_or("make_request")?;
    let blank_url = json!({"url": "   "}).as_object().ok_or("obj")?.clone();
    assert!(scrapling_tools::validate_args(make_req, &blank_url).is_err());
    let huge = json!({"url": "https://example.org", "data": "x".repeat(9000)})
        .as_object()
        .ok_or("obj")?
        .clone();
    assert!(scrapling_tools::validate_args(make_req, &huge).is_err());
    let ok_req = json!({"url": "https://example.org", "retries": 2, "verify": true})
        .as_object()
        .ok_or("obj")?
        .clone();
    assert!(scrapling_tools::validate_args(make_req, &ok_req).is_ok());

    let actions_spec = scrapling_tools::find("browser_actions").ok_or("browser_actions")?;
    for bad in [
        json!({"session_id": "s1", "actions": []}),
        json!({"session_id": "s1", "actions": "click"}),
        json!({"session_id": "s".repeat(129), "actions": [{"type": "click"}]}),
        json!({"session_id": "bad\0id", "actions": [{"type": "click"}]}),
    ] {
        let map = bad.as_object().ok_or("obj")?.clone();
        assert!(scrapling_tools::validate_args(actions_spec, &map).is_err());
    }
    let ok_actions = json!({"session_id": "s1", "actions": [{"type": "click"}]})
        .as_object()
        .ok_or("obj")?
        .clone();
    assert!(scrapling_tools::validate_args(actions_spec, &ok_actions).is_ok());

    let save_spec = scrapling_tools::find("browser_save_state").ok_or("save")?;
    for bad_path in [
        "",
        "a\0b.json",
        "../x.json",
        "dir/../x.json",
        &"a".repeat(261),
    ] {
        let map = json!({"session_id": "s1", "path": bad_path})
            .as_object()
            .ok_or("obj")?
            .clone();
        assert!(
            scrapling_tools::validate_args(save_spec, &map).is_err(),
            "bad path should fail: {bad_path:?}"
        );
    }
    let ok_path = json!({"session_id": "s1", "path": "state/session.json"})
        .as_object()
        .ok_or("obj")?
        .clone();
    assert!(scrapling_tools::validate_args(save_spec, &ok_path).is_ok());

    let open_spec = scrapling_tools::find("browser_open").ok_or("open")?;
    for bad_cdp in [
        "not-a-url",
        "http://127.0.0.1:9222/devtools/browser/abc",
        "ws://localhost:9222/devtools/browser/abc",
        "ws://127.0.0.1/devtools/browser/abc",
        "ws://user:pass@127.0.0.1:9222/devtools/browser/abc",
        "ws://127.0.0.1:9222/devtools/browser/abc?x=1",
        "ws://127.0.0.1:9222/devtools/browser/abc#f",
        "ws://127.0.0.1:9222/other/abc",
        "ws://127.0.0.1:9222/devtools/browser/",
        "ws://127.0.0.1:9222/devtools/browser/bad_id!",
    ] {
        let map = json!({"cdp_url": bad_cdp})
            .as_object()
            .ok_or("obj")?
            .clone();
        assert!(
            scrapling_tools::validate_args(open_spec, &map).is_err(),
            "bad cdp should fail: {bad_cdp}"
        );
    }
    let ok_cdp = json!({"cdp_url": "ws://127.0.0.1:9222/devtools/browser/abc-123"})
        .as_object()
        .ok_or("obj")?
        .clone();
    assert!(scrapling_tools::validate_args(open_spec, &ok_cdp).is_ok());
    Ok(())
}

#[test]
fn dispatch_cli_http_and_mcp_cover_error_branches() -> Result<(), Box<dyn std::error::Error>> {
    use numera_core::{
        cli::application::Application, ownership::registry::Registry, storage::repo::ProfileRepo,
    };
    let temp = common::TempDirectory::new("scrapling-branches")?;
    let root = temp.path();

    // Origin syntax, credentials, fragment, and deadline clamp branches.
    let bad_origin = scrapling_tools::dispatch(
        root,
        "make_request",
        json!({"url": "https://example.org"})
            .as_object()
            .ok_or("obj")?
            .clone(),
        Some("https://example.org/path"),
        Some(0),
        || false,
    )?;
    assert_eq!(bad_origin.failure_code.as_deref(), Some("origin_denied"));

    let cred_url = scrapling_tools::dispatch(
        root,
        "make_request",
        json!({"url": "https://user:pass@example.org/"})
            .as_object()
            .ok_or("obj")?
            .clone(),
        Some("https://example.org"),
        Some(999_999),
        || false,
    )?;
    assert_eq!(cred_url.failure_code.as_deref(), Some("origin_denied"));

    let frag_url = scrapling_tools::dispatch(
        root,
        "make_request",
        json!({"url": "https://example.org/#top"})
            .as_object()
            .ok_or("obj")?
            .clone(),
        Some("https://example.org"),
        None,
        || false,
    )?;
    assert_eq!(frag_url.failure_code.as_deref(), Some("origin_denied"));

    // CLI execution through Application -> automation_commands -> scrapling_command.
    let repo = ProfileRepo::open(root.to_path_buf(), None, None)?;
    let sessions = Registry::new(root.to_path_buf(), "fixture-host".into(), None)?;
    let installed = std::collections::BTreeMap::new();
    let app = Application {
        root,
        home: root,
        repo: &repo,
        installed: &installed,
        host: "fixture-host",
        password: None,
        environment_token: false,
        sessions: &sessions,
        browser: None,
    };

    let tools_args = json!({"command": "scrapling", "scrapling_command": "tools"})
        .as_object()
        .ok_or("obj")?
        .clone();
    let tools_out = app.execute(&tools_args, 1_700_000_000.0, |_| Ok(true))?;
    assert_eq!(tools_out.exit, 0);
    assert_eq!(tools_out.payload["tool_count"], 17);

    let bad_args_cli = json!({
        "command": "scrapling",
        "scrapling_command": "run",
        "tool": "list_sessions",
        "args": "not-json"
    })
    .as_object()
    .ok_or("obj")?
    .clone();
    let bad_args_out = app.execute(&bad_args_cli, 1_700_000_000.0, |_| Ok(true))?;
    assert_eq!(bad_args_out.exit, 1);

    let run_missing_rt = json!({
        "command": "scrapling",
        "scrapling_command": "run",
        "tool": "list_sessions",
        "args": "{}"
    })
    .as_object()
    .ok_or("obj")?
    .clone();
    let run_out = app.execute(&run_missing_rt, 1_700_000_000.0, |_| Ok(true))?;
    assert_eq!(run_out.exit, 1);
    assert_eq!(run_out.payload["failure_code"], "runtime_invalid");

    let run_missing_tool = json!({"command": "scrapling", "scrapling_command": "run"})
        .as_object()
        .ok_or("obj")?
        .clone();
    assert_eq!(
        app.execute(&run_missing_tool, 1_700_000_000.0, |_| Ok(true))?
            .exit,
        1
    );

    let unknown_sub = json!({"command": "scrapling", "scrapling_command": "bogus"})
        .as_object()
        .ok_or("obj")?
        .clone();
    assert_eq!(
        app.execute(&unknown_sub, 1_700_000_000.0, |_| Ok(true))?
            .exit,
        1
    );

    let status_args = json!({"command": "scrapling", "scrapling_command": "status"})
        .as_object()
        .ok_or("obj")?
        .clone();
    assert_eq!(
        app.execute(&status_args, 1_700_000_000.0, |_| Ok(true))?
            .exit,
        0
    );

    let upd_cfg = json!({
        "command": "scrapling",
        "scrapling_command": "update",
        "update_command": "config",
        "auto_update": "false"
    })
    .as_object()
    .ok_or("obj")?
    .clone();
    assert_eq!(
        app.execute(&upd_cfg, 1_700_000_000.0, |_| Ok(true))?.exit,
        0
    );

    // HTTP malformed JSON, non-object JSON, non-object args, and flat deadline_ms handling.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    runtime.block_on(async {
        let router = numera_core::http::application::router(
            root.to_path_buf(),
            "test-token",
            "",
            None,
            "fixture-host",
            Default::default(),
        )
        .await?;
        for body in ["{bad", "[]", r#"{"args":"not-object"}"#] {
            let res = router
                .clone()
                .oneshot(
                    Request::builder()
                        .method("POST")
                        .uri("/api/scrapling/tools/list_sessions")
                        .header("authorization", "Bearer test-token")
                        .header("content-type", "application/json")
                        .body(Body::from(body))?,
                )
                .await?;
            assert_eq!(res.status(), StatusCode::BAD_REQUEST, "body={body}");
        }
        let flat_res = router
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/scrapling/tools/list_sessions")
                    .header("authorization", "Bearer test-token")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"deadline_ms":5000}"#))?,
            )
            .await?;
        assert_eq!(flat_res.status(), StatusCode::SERVICE_UNAVAILABLE);

        let bad_tool_args = router
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/scrapling/tools/browser_actions")
                    .header("authorization", "Bearer test-token")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"session_id":"s1","actions":[]}"#))?,
            )
            .await?;
        assert_eq!(bad_tool_args.status(), StatusCode::BAD_REQUEST);
        Ok::<_, Box<dyn std::error::Error>>(())
    })?;

    // Stdio MCP tools/call validation error paths without spawning a child process.
    for (id, arguments, needle) in [
        (
            9,
            json!({"detach": true, "url": "https://example.org"}),
            "inline",
        ),
        (10, json!({"url": "   "}), "required"),
    ] {
        let call_bytes = serde_json::to_vec(&json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": "tools/call",
            "params": {"name": "make_request", "arguments": arguments}
        }))?;
        let mut call_out = Vec::new();
        mcp_command::serve(
            Path::new("nonexistent-native-fixture"),
            None,
            None,
            &mut std::io::Cursor::new(call_bytes),
            &mut call_out,
        )?;
        let call_json: Value = serde_json::from_slice(&call_out)?;
        assert_eq!(call_json["result"]["isError"], true);
        let text = call_json["result"]["content"][0]["text"]
            .as_str()
            .ok_or("missing stdio MCP error text")?;
        assert!(text.contains(needle), "unexpected error text: {text}");
    }
    temp.cleanup()?;
    Ok(())
}
