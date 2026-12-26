//! Load-bearing v0.60.0 tests for embedded catalogs, Accept-Language formatting,
//! HTTP `/api/catalog/*`, CLI `catalog`, and bulk soft-delete Trash behavior.
use axum::{
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode},
};
use numera_core::{
    catalog::{
        self, format_accept_language, parse_language_code, parse_timezone, webgl_renderers_for,
    },
    cli, devices,
    http::application::router,
    storage::dashboard::DashboardStore,
};
use serde_json::{Value, json};
use std::{collections::BTreeMap, time::Duration};
use tower::ServiceExt;

mod common;

type TestResult = Result<(), Box<dyn std::error::Error>>;

async fn send_json(
    app: &axum::Router,
    method: Method,
    uri: &str,
    payload: Option<Value>,
) -> Result<(StatusCode, Value), Box<dyn std::error::Error>> {
    let mut builder = Request::builder()
        .method(method)
        .uri(uri)
        .header("authorization", "Bearer fixture-api");
    let body = match payload {
        Some(value) => {
            builder = builder.header("content-type", "application/json");
            Body::from(serde_json::to_vec(&value)?)
        }
        None => Body::empty(),
    };
    let response = tokio::time::timeout(
        Duration::from_secs(5),
        app.clone().oneshot(builder.body(body)?),
    )
    .await??;
    let status = response.status();
    let bytes = to_bytes(response.into_body(), 2 * 1024 * 1024).await?;
    let json_body = serde_json::from_slice(&bytes)?;
    Ok((status, json_body))
}

fn save_profile(root: &std::path::Path, id: &str, name: &str) -> TestResult {
    DashboardStore::new(root.to_path_buf(), None).save(
        json!({
            "id": id,
            "name": name,
            "folder": "Work",
            "engine": "camoufox",
            "os": "Windows",
            "seed": 7
        }),
        Default::default(),
        None,
        None,
        1_700_000_000.0,
    )?;
    Ok(())
}

#[test]
fn embedded_catalog_matches_exact_captured_counts() -> TestResult {
    let full = devices::full_catalog()?;
    let c = full.counts();
    assert_eq!(c.webgl_vendors, 10);
    assert_eq!(c.webgl_renderers, 555);
    assert_eq!(c.timezones, 251);
    assert_eq!(c.languages, 563);
    assert_eq!(c.fonts, 214);
    assert_eq!(c.countries, 148);
    assert_eq!(c.orbita_versions, 53);
    assert_eq!(c.desktop_resolutions, 46);
    assert_eq!(c.android_resolutions, 24);
    assert_eq!(c.cpu_threads, 11);
    assert_eq!(c.ram_options, 7);
    assert_eq!(c.os_presets, 6);
    assert_eq!(c.default_bookmarks, 23);
    assert_eq!(c.geo_accuracy_steps, 8);
    assert_eq!(c.columns, 18);
    assert_eq!(c.start_url_modes, 3);
    assert_eq!(c.proxy_types, 3);

    assert_eq!(full.timezone_entries.len(), 251);
    assert_eq!(full.language_entries.len(), 563);
    assert_eq!(
        full.presets.cpu_threads,
        vec![2, 4, 6, 8, 10, 12, 16, 20, 24, 32, 64]
    );
    assert_eq!(full.presets.ram_options, vec![1, 2, 4, 6, 8, 16, 32]);
    assert_eq!(
        full.presets.geo_accuracy_steps,
        vec![10, 20, 30, 50, 60, 70, 90, 100]
    );

    let os_labels: Vec<&str> = full
        .presets
        .os_presets
        .iter()
        .map(|os| os.label.as_str())
        .collect();
    assert_eq!(
        os_labels,
        vec![
            "Windows 11",
            "Windows 10",
            "Mac Intel",
            "Mac ARM",
            "Linux",
            "Android"
        ]
    );

    let nvidia = webgl_renderers_for("Google Inc. (NVIDIA)")?.ok_or("missing NVIDIA vendor")?;
    assert_eq!(nvidia.len(), 205);
    assert!(webgl_renderers_for("Unknown Vendor")?.is_none());

    // Ensure legacy device sampling accessor stays backward compatible.
    let mut sampler = devices::SeededSampler::new(42);
    let fonts = devices::sample_fonts(&mut sampler, "android")?;
    assert!(!fonts.is_empty());
    Ok(())
}

#[test]
fn language_timezone_parsers_and_accept_language_formatter() {
    assert_eq!(
        parse_language_code("English (United States) (en-US)"),
        Some("en-US")
    );
    assert_eq!(parse_language_code("Afrikaans (af)"), Some("af"));
    assert_eq!(parse_language_code("no-tag"), None);

    let tz = parse_timezone("America/New_York (\u{2212}05:00)");
    assert_eq!(tz.iana, "America/New_York");
    assert_eq!(tz.offset, "-05:00");

    let tz_pos = parse_timezone("Pacific/Tarawa (+12:00)");
    assert_eq!(tz_pos.iana, "Pacific/Tarawa");
    assert_eq!(tz_pos.offset, "+12:00");

    assert_eq!(format_accept_language(&[]), "");
    assert_eq!(format_accept_language(&["  ", ""]), "");
    assert_eq!(format_accept_language(&["en"]), "en");
    assert_eq!(format_accept_language(&["en-US"]), "en-US,en;q=0.9");
    assert_eq!(
        format_accept_language(&["en-US", "en-us"]),
        "en-US,en;q=0.9"
    );
    assert_eq!(
        format_accept_language(&["en-US", "fr-FR", "de"]),
        "en-US,fr-FR;q=0.9,de;q=0.8"
    );
    assert_eq!(
        format_accept_language(&["en-US", "en", "fr-FR"]),
        "en-US,en;q=0.9,fr-FR;q=0.8"
    );

    let twelve = [
        "en-US", "fr-FR", "de-DE", "es-ES", "it-IT", "pt-BR", "nl-NL", "pl-PL", "sv-SE", "da-DK",
        "fi-FI", "nb-NO",
    ];
    let header = format_accept_language(&twelve);
    assert!(header.ends_with("fi-FI;q=0.1,nb-NO;q=0.1"), "{header}");
}

#[test]
fn cli_catalog_command_mirrors_sections_and_errors() -> TestResult {
    let command = cli::registry();
    assert!(command.find_subcommand("catalog").is_some());

    let summary = catalog::summary()?;
    assert_eq!(summary["counts"]["webgl_vendors"], 10);
    assert_eq!(summary["counts"]["webgl_renderers"], 555);
    assert_eq!(catalog::section("languages")?["count"], 563);
    assert_eq!(catalog::section("geo-accuracy-steps")?["count"], 8);
    assert_eq!(catalog::section("columns")?["count"], 18);
    assert!(catalog::section("does-not-exist").is_err());
    Ok(())
}

#[test]
fn http_catalog_routes_return_expected_sections_and_404() -> TestResult {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()?;
    runtime.block_on(async {
        let temporary = common::TempDirectory::new("v060-catalog-http")?;
        let app = tokio::time::timeout(
            Duration::from_secs(5),
            router(
                temporary.path().to_path_buf(),
                "fixture-api",
                "",
                None,
                "fixture-host",
                BTreeMap::new(),
            ),
        )
        .await??;

        let (st, summary) = send_json(&app, Method::GET, "/api/catalog", None).await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(summary["counts"]["webgl_vendors"], 10);
        assert_eq!(summary["counts"]["webgl_renderers"], 555);
        assert_eq!(summary["counts"]["timezones"], 251);
        assert_eq!(summary["counts"]["languages"], 563);
        assert_eq!(summary["counts"]["fonts"], 214);
        assert_eq!(summary["counts"]["countries"], 148);
        assert_eq!(summary["counts"]["orbita_versions"], 53);
        assert_eq!(summary["counts"]["desktop_resolutions"], 46);
        assert_eq!(summary["counts"]["android_resolutions"], 24);
        assert_eq!(summary["counts"]["default_bookmarks"], 23);
        assert_eq!(summary["counts"]["geo_accuracy_steps"], 8);
        assert_eq!(summary["counts"]["columns"], 18);

        let (st, webgl) = send_json(&app, Method::GET, "/api/catalog/webgl", None).await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(webgl["vendor_count"], 10);
        assert_eq!(webgl["renderer_count"], 555);

        let (st, all) = send_json(&app, Method::GET, "/api/catalog/all", None).await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(all["fonts"].as_array().map(Vec::len), Some(214));
        assert_eq!(all["countries"].as_array().map(Vec::len), Some(148));

        let (st, missing) =
            send_json(&app, Method::GET, "/api/catalog/nonexistent-section", None).await?;
        assert_eq!(st, StatusCode::NOT_FOUND);
        assert!(missing["detail"].is_string());

        Ok(())
    })
}

#[test]
fn bulk_delete_supports_trash_default_and_explicit_permanent() -> TestResult {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()?;
    runtime.block_on(async {
        let temporary = common::TempDirectory::new("v060-bulk-trash")?;
        let root = temporary.path();
        save_profile(root, "p-soft-1", "Soft One")?;
        save_profile(root, "p-soft-2", "Soft Two")?;
        save_profile(root, "p-trash-flag", "Trash Flag")?;
        save_profile(root, "p-hard-1", "Hard One")?;
        save_profile(root, "p-hard-flag", "Hard Flag")?;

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

        // 1. Explicit `permanent: false` moves profiles to Trash and reports `trashed: true`.
        let (st, body) = send_json(
            &app,
            Method::POST,
            "/api/profiles/delete",
            Some(json!({ "ids": ["p-soft-1", "p-soft-2", "missing-id"], "permanent": false })),
        )
        .await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["trashed"], true);
        assert_eq!(body["removed"], json!(["p-soft-1", "p-soft-2"]));
        assert_eq!(body["missing"], json!(["missing-id"]));
        assert_eq!(body["failed"], json!([]));

        // Omitted flags preserve the historical 3-key permanent-delete contract.
        save_profile(root, "p-legacy-hard", "Legacy Hard")?;
        let (st, legacy) = send_json(
            &app,
            Method::POST,
            "/api/profiles/delete",
            Some(json!({ "ids": ["p-legacy-hard"] })),
        )
        .await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(
            legacy,
            json!({ "removed": ["p-legacy-hard"], "missing": [], "failed": [] })
        );

        let (st, trash_list) = send_json(&app, Method::GET, "/api/profiles/trash", None).await?;
        assert_eq!(st, StatusCode::OK);
        let ids: Vec<&str> = trash_list
            .as_array()
            .ok_or("trash list not array")?
            .iter()
            .filter_map(|item| item["profile_id"].as_str())
            .collect();
        assert!(ids.contains(&"p-soft-1"));
        assert!(ids.contains(&"p-soft-2"));

        // Restore one profile cleanly.
        let (st, restored) =
            send_json(&app, Method::POST, "/api/profiles/p-soft-1/restore", None).await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(restored["profile_id"], "p-soft-1");

        // 2. Explicit `trash: true` moves to Trash.
        let (st, body) = send_json(
            &app,
            Method::POST,
            "/api/profiles/delete",
            Some(json!({ "ids": ["p-trash-flag"], "trash": true })),
        )
        .await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["trashed"], true);
        assert_eq!(body["removed"], json!(["p-trash-flag"]));

        // 3. Explicit `permanent: true` permanently deletes (not in Trash).
        let (st, body) = send_json(
            &app,
            Method::POST,
            "/api/profiles/delete",
            Some(json!({ "ids": ["p-hard-1"], "permanent": true })),
        )
        .await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["trashed"], false);
        assert_eq!(body["removed"], json!(["p-hard-1"]));

        // 4. Explicit `trash: false` permanently deletes (not in Trash).
        let (st, body) = send_json(
            &app,
            Method::POST,
            "/api/profiles/delete",
            Some(json!({ "ids": ["p-hard-flag"], "trash": false })),
        )
        .await?;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body["trashed"], false);
        assert_eq!(body["removed"], json!(["p-hard-flag"]));

        let (st, trash_after) = send_json(&app, Method::GET, "/api/profiles/trash", None).await?;
        assert_eq!(st, StatusCode::OK);
        let after_ids: Vec<&str> = trash_after
            .as_array()
            .ok_or("trash list not array")?
            .iter()
            .filter_map(|item| item["profile_id"].as_str())
            .collect();
        assert!(!after_ids.contains(&"p-hard-1"));
        assert!(!after_ids.contains(&"p-hard-flag"));
        assert!(after_ids.contains(&"p-trash-flag"));

        // 5. Validation errors for invalid/conflicting flags.
        for bad in [
            json!({ "ids": ["p-soft-1"], "permanent": "yes" }),
            json!({ "ids": ["p-soft-1"], "trash": 1 }),
            json!({ "ids": ["p-soft-1"], "permanent": true, "trash": true }),
            json!({ "ids": ["p-soft-1"], "permanent": false, "trash": false }),
        ] {
            let (st, _) = send_json(&app, Method::POST, "/api/profiles/delete", Some(bad)).await?;
            assert_eq!(st, StatusCode::BAD_REQUEST);
        }

        Ok(())
    })
}

#[test]
fn catalog_sections_aliases_and_error_formatting() -> TestResult {
    for section_name in catalog::SECTION_NAMES {
        let value = catalog::section(section_name)?;
        assert!(!value.is_null(), "section {section_name} returned null");
    }
    assert!(catalog::section("")?.get("counts").is_some());
    assert!(catalog::section("summary")?.get("counts").is_some());
    assert!(catalog::section("resolutions")?.get("desktop").is_some());
    assert!(catalog::counts()?.languages == 563);
    assert!(catalog::parse_timezone("UTC").offset.is_empty());

    let err = catalog::CatalogError::UnknownSection("nope".into());
    assert!(err.to_string().contains("nope"));
    assert!(std::error::Error::source(&err).is_none());
    let init_err = catalog::CatalogError::InitFailed;
    assert!(init_err.to_string().contains("initialization"));
    assert!(std::error::Error::source(&init_err).is_none());
    let json_err = serde_json::from_str::<Value>("{invalid")
        .err()
        .ok_or("expected json error")?;
    let wrapped = catalog::CatalogError::from(json_err);
    assert!(wrapped.to_string().contains("JSON"));
    assert!(std::error::Error::source(&wrapped).is_some());
    Ok(())
}

#[test]
fn cli_application_and_v050_commands_execute_and_render() -> TestResult {
    use numera_core::{
        cli::{application::Application, output::Output},
        ownership::registry::Registry,
        storage::repo::ProfileRepo,
    };
    let temp = common::TempDirectory::new("v060-cli-coverage")?;
    let root = temp.path();
    let repo = ProfileRepo::open(root.to_path_buf(), None, None)?;
    let sessions = Registry::new(root.to_path_buf(), "fixture-host".into(), None)?;
    let installed = BTreeMap::new();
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
    let now = 1_700_000_000.0;
    let exec_human = |payload: Value| -> Result<
        numera_core::cli::profile_commands::Outcome,
        Box<dyn std::error::Error>,
    > {
        let map = payload.as_object().ok_or("object")?.clone();
        let mut out = Output::new(Vec::new(), Vec::new(), false, false);
        Ok(app.execute_with_output(
            &map,
            now,
            |_| Ok(true),
            || false,
            || Ok(String::new()),
            &mut out,
        )?)
    };

    // Catalog summary, list section (>25 items), webgl, presets, and unknown error.
    assert_eq!(exec_human(json!({"command": "catalog"}))?.exit, 0);
    assert_eq!(
        exec_human(json!({"command": "catalog", "section": "fonts"}))?.exit,
        0
    );
    assert_eq!(
        exec_human(json!({"command": "catalog", "section": "webgl"}))?.exit,
        0
    );
    assert_eq!(
        exec_human(json!({"command": "catalog", "section": "presets"}))?.exit,
        0
    );
    assert_eq!(
        exec_human(json!({"command": "catalog", "section": "missing"}))?.exit,
        1
    );

    // Core workspace commands through Application::execute_with_output.
    assert_eq!(exec_human(json!({"command": "engines"}))?.exit, 0);
    assert_eq!(
        exec_human(json!({"command": "engines", "engines_command": "status"}))?.exit,
        0
    );
    assert_eq!(exec_human(json!({"command": "default-engine"}))?.exit, 0);
    assert_eq!(
        exec_human(json!({"command": "config", "config_command": "show"}))?.exit,
        0
    );
    assert_eq!(exec_human(json!({"command": "list"}))?.exit, 0);
    assert_eq!(exec_human(json!({"command": "collisions"}))?.exit, 0);
    assert_eq!(exec_human(json!({"command": "health"}))?.exit, 0);
    assert_eq!(
        exec_human(json!({"command": "pool", "pool_command": "list"}))?.exit,
        0
    );
    assert_eq!(
        exec_human(json!({"command": "jobs", "jobs_command": "list"}))?.exit,
        0
    );
    assert_eq!(
        exec_human(json!({"command": "folder", "folder_command": "list"}))?.exit,
        0
    );
    assert_eq!(
        exec_human(json!({"command": "token", "token_command": "list"}))?.exit,
        0
    );
    assert_eq!(
        exec_human(json!({"command": "schedule", "schedule_command": "list"}))?.exit,
        0
    );
    assert_eq!(
        exec_human(json!({"command": "ext", "ext_command": "installed"}))?.exit,
        0
    );
    assert_eq!(
        exec_human(json!({"command": "vault", "vault_command": "status"}))?.exit,
        0
    );
    assert_eq!(exec_human(json!({"command": "capabilities"}))?.exit, 0);
    assert_eq!(exec_human(json!({"command": "support"}))?.exit, 0);

    // Profile create, show, check, edit, regen, audit-fingerprint, search, and trash lifecycle.
    let created = exec_human(json!({
        "command": "create",
        "name": "cli-alpha",
        "os": "windows",
        "locale": "en-US"
    }))?;
    assert_eq!(created.exit, 0);
    let pid = created.payload["profile"]["id"]
        .as_str()
        .ok_or("created id")?
        .to_owned();
    assert_eq!(exec_human(json!({"command": "show", "ref": &pid}))?.exit, 0);
    assert_eq!(
        exec_human(json!({"command": "check", "ref": &pid}))?.exit,
        0
    );
    assert_eq!(
        exec_human(json!({"command": "edit", "ref": &pid, "notes": "updated"}))?.exit,
        0
    );
    assert_eq!(
        exec_human(json!({"command": "regen", "ref": &pid}))?.exit,
        0
    );
    assert_eq!(
        exec_human(json!({"command": "audit-fingerprint", "id": &pid}))?.exit,
        0
    );
    assert_eq!(
        exec_human(json!({"command": "audit-fingerprint", "id": "missing-prof"}))?.exit,
        1
    );
    assert_eq!(
        exec_human(json!({"command": "search", "query": "cli-alpha"}))?.exit,
        0
    );
    assert_eq!(
        exec_human(json!({"command": "cache", "cache_command": "status"}))?.exit,
        0
    );
    assert_eq!(
        exec_human(json!({"command": "cache", "cache_command": "clean"}))?.exit,
        0
    );

    // Trash empty list, soft-delete abort, missing, single soft-delete, list, restore, purge, empty.
    assert_eq!(
        exec_human(json!({"command": "trash", "trash_command": "list"}))?.exit,
        0
    );
    let abort_map = json!({"command": "delete", "ref": [&pid], "trash": true, "yes": false})
        .as_object()
        .ok_or("obj")?
        .clone();
    let aborted = app.execute(&abort_map, now, |_| Ok(false))?;
    assert_eq!(aborted.payload["aborted"], true);
    let missing_map =
        json!({"command": "delete", "ref": ["does-not-exist"], "trash": true, "yes": true})
            .as_object()
            .ok_or("obj")?
            .clone();
    assert_eq!(app.execute(&missing_map, now, |_| Ok(true))?.exit, 1);
    assert_eq!(
        exec_human(json!({"command": "delete", "ref": [&pid], "trash": true, "yes": true}))?.exit,
        0
    );
    assert_eq!(
        exec_human(json!({"command": "trash", "trash_command": "list"}))?.exit,
        0
    );
    assert_eq!(
        exec_human(json!({"command": "trash", "trash_command": "restore", "id": &pid}))?.exit,
        0
    );
    assert_eq!(
        exec_human(json!({"command": "delete", "ref": [&pid], "trash": true, "yes": true}))?.exit,
        0
    );
    assert_eq!(
        exec_human(json!({"command": "trash", "trash_command": "purge", "id": &pid}))?.exit,
        0
    );
    assert_eq!(
        exec_human(json!({"command": "trash", "trash_command": "purge", "id": "not-in-trash"}))?
            .exit,
        0
    );
    assert_eq!(
        exec_human(json!({"command": "trash", "trash_command": "empty"}))?.exit,
        0
    );

    // Error guards on detach, update config, and unknown command.
    assert!(exec_human(json!({"command": "list", "detach": true})).is_err());
    assert!(exec_human(json!({"command": "no-such-cmd"})).is_err());
    assert_eq!(
        exec_human(json!({"command": "update", "update_command": "config"}))?.exit,
        0
    );
    assert_eq!(
        exec_human(json!({"command": "update", "update_command": "config", "clean_old_versions_on_update": "true"}))?.exit,
        0
    );

    let other_sessions = Registry::new(root.join("other"), "other-host".into(), None)?;
    let mismatched = Application {
        sessions: &other_sessions,
        ..app
    };
    let list_map = json!({"command": "list"}).as_object().ok_or("obj")?.clone();
    assert!(mismatched.execute(&list_map, now, |_| Ok(true)).is_err());

    // open_store normal open and vault resume validation errors.
    let empty_map = serde_json::Map::new();
    let _ = numera_core::cli::application::open_store(root, &empty_map, None)?;
    let resume_no_pw = json!({"vault_command": "resume"})
        .as_object()
        .ok_or("obj")?
        .clone();
    assert!(numera_core::cli::application::open_store(root, &resume_no_pw, None).is_err());
    let resume_no_new = json!({"vault_command": "resume", "password": "old"})
        .as_object()
        .ok_or("obj")?
        .clone();
    assert!(numera_core::cli::application::open_store(root, &resume_no_new, None).is_err());

    // execute_browser_with_output error guards.
    let exec_browser = |payload: Value| {
        let map = payload.as_object().cloned().unwrap_or_default();
        let mut out = Output::new(Vec::new(), Vec::new(), false, false);
        app.execute_browser_with_output(&map, now, || false, &mut out)
    };
    let mut mismatch_out = Output::new(Vec::new(), Vec::new(), false, false);
    assert!(
        mismatched
            .execute_browser_with_output(&list_map, now, || false, &mut mismatch_out)
            .is_err()
    );
    assert!(exec_browser(json!({"command": "tls", "detach": true})).is_err());
    assert!(exec_browser(json!({"command": "list"})).is_err());
    assert!(exec_browser(json!({"command": "proxy", "proxy_command": "bad"})).is_err());
    for cmd in ["tls", "align", "warmup"] {
        assert!(exec_browser(json!({"command": cmd})).is_err(), "{cmd}");
    }

    // execute() error guards when browser runtime is absent.
    for payload in [
        json!({"command": "launch", "ref": "missing"}),
        json!({"command": "attach", "ref": "missing", "port": 0}),
        json!({"command": "attach", "ref": "missing"}),
        json!({"command": "warmup", "ref": "missing"}),
        json!({"command": "schedule", "schedule_command": "run-due"}),
        json!({"command": "tls", "ref": "missing"}),
        json!({"command": "dns", "ref": "missing"}),
        json!({"command": "proxy", "proxy_command": "test", "ref": "missing"}),
        json!({"command": "trust", "ref": "missing"}),
        json!({"command": "align", "ref": "missing"}),
        json!({"command": "cookies", "cookies_command": "list", "ref": "missing"}),
        json!({"command": "proxy", "proxy_command": "invalid"}),
        json!({"command": "pool", "pool_command": "bogus"}),
        json!({"command": "ext", "ext_command": "bogus"}),
        json!({"command": "unknown_cmd"}),
    ] {
        let map = payload.as_object().ok_or("obj")?.clone();
        assert!(
            app.execute(&map, now, |_| Ok(true)).is_err(),
            "expected err for {payload}"
        );
    }

    // stop, pool (remove/archive/export), ext (default-list), and permanent delete.
    let stop_map = json!({"command": "stop", "ref": "missing"})
        .as_object()
        .ok_or("obj")?
        .clone();
    assert_eq!(app.execute(&stop_map, now, |_| Ok(true))?.exit, 1);
    for pool_payload in [
        json!({"command": "pool", "pool_command": "remove", "id": ["p-none"]}),
        json!({"command": "pool", "pool_command": "archive", "id": ["p-none"]}),
        json!({"command": "pool", "pool_command": "export", "id": []}),
    ] {
        let map = pool_payload.as_object().ok_or("obj")?.clone();
        let _ = app.execute(&map, now, |_| Ok(true))?;
    }
    let ext_def = json!({"command": "ext", "ext_command": "default-list"})
        .as_object()
        .ok_or("obj")?
        .clone();
    let _ = app.execute(&ext_def, now, |_| Ok(true));
    let perm_created = exec_human(json!({
        "command": "create",
        "name": "cli-perm",
        "os": "windows",
        "locale": "en-US"
    }))?;
    let perm_id = perm_created.payload["profile"]["id"]
        .as_str()
        .ok_or("perm id")?
        .to_owned();
    let perm_del = json!({"command": "delete", "ref": [&perm_id], "yes": true})
        .as_object()
        .ok_or("obj")?
        .clone();
    assert_eq!(app.execute(&perm_del, now, |_| Ok(true))?.exit, 0);

    temp.cleanup()?;
    Ok(())
}
