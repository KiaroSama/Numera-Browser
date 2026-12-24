//! Contract tests covering fingerprint audit rules, Trash errors/lifecycle,
//! extension commands, Camoufox config/geo helpers, and HTTP update routes.
use axum::{
    body::Body,
    http::{Method, Request, StatusCode},
};
use numera_core::{
    browser::sdk::{camoufox_config, camoufox_geo},
    cli::extension_commands,
    domain::fingerprint_audit::{AuditGrade, audit_profile_fingerprint},
    http::application::router,
    storage::trash::{
        TrashError, empty_trash, list_trashed, move_to_trash, purge_trashed, restore_from_trash,
    },
};
use serde_json::json;
use std::{collections::BTreeMap, fs, io, time::Duration};
use tower::ServiceExt;

use super::common;

#[test]
fn fingerprint_audit_covers_all_rule_branches() {
    let missing_os = audit_profile_fingerprint(&json!({"id": "m1"}), None);
    assert_eq!(missing_os.grade, AuditGrade::Warn);

    let win_bad = json!({
        "id": "wb1",
        "engine": "camoufox",
        "fingerprint": {
            "os": "windows",
            "user_agent": "Mozilla/5.0 (Macintosh; Intel Mac OS X 14_0) Chrome/128.0.0.0",
            "platform": "MacIntel",
            "webgl_vendor": "Apple Inc.",
            "webgl_renderer": "ANGLE (Google, SwiftShader)",
            "screen_width": 390,
            "screen_height": 844,
            "is_mobile": true,
            "locale": "ja-JP",
            "timezone": "Europe/Berlin",
            "languages": ["fr-FR"],
            "mac_address_mode": "custom",
            "mac_address": "not-a-mac"
        }
    });
    let r = audit_profile_fingerprint(&win_bad, Some("US"));
    assert_eq!(r.grade, AuditGrade::Risk);
    assert!(r.findings.len() >= 4);

    let mac_bad = json!({
        "id": "mb1",
        "engine": "playwright",
        "fingerprint": {
            "os": "macos",
            "user_agent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/128.0.0.0",
            "platform": "Win32",
            "webgl_vendor": "Google Inc. (NVIDIA)",
            "webgl_renderer": "NVIDIA GeForce RTX 4090 Direct3D11",
            "screen_width": 1440,
            "screen_height": 900,
            "is_mobile": false,
            "locale": "en-US",
            "timezone": "America/New_York",
            "languages": ["en-US"]
        }
    });
    assert!(
        !audit_profile_fingerprint(&mac_bad, Some("JP"))
            .findings
            .is_empty()
    );

    let linux_bad = json!({
        "id": "lb1",
        "engine": "patchright",
        "fingerprint": {
            "os": "linux",
            "user_agent": "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0)",
            "platform": "iPhone",
            "webgl_vendor": "Apple Inc.",
            "webgl_renderer": "Apple GPU",
            "screen_width": 1920,
            "screen_height": 1080,
            "is_mobile": false,
            "locale": "en-GB",
            "timezone": "Europe/London",
            "languages": ["en-GB"]
        }
    });
    assert!(
        !audit_profile_fingerprint(&linux_bad, Some("DE"))
            .findings
            .is_empty()
    );

    let android_ok = json!({
        "id": "an1",
        "engine": "playwright",
        "fingerprint": {
            "os": "android",
            "user_agent": "Mozilla/5.0 (Linux; Android 14; Pixel 8) Chrome/128.0.0.0 Mobile",
            "platform": "Linux armv8l",
            "webgl_vendor": "Qualcomm",
            "webgl_renderer": "Adreno (TM) 740",
            "screen_width": 412,
            "screen_height": 915,
            "is_mobile": true,
            "locale": "en-US",
            "timezone": "America/Los_Angeles",
            "languages": ["en-US", "en"]
        }
    });
    let _ = audit_profile_fingerprint(&android_ok, Some("US"));
}

#[test]
fn trash_errors_and_corrupt_meta_contracts() -> Result<(), Box<dyn std::error::Error>> {
    use std::error::Error;
    assert_eq!(TrashError::InvalidId("bad".into()).to_string(), "bad");
    assert_eq!(TrashError::NotFound("miss".into()).to_string(), "miss");
    assert_eq!(TrashError::Conflict("dup".into()).to_string(), "dup");
    assert_eq!(
        TrashError::CorruptMeta("corrupt".into()).to_string(),
        "corrupt"
    );
    assert!(TrashError::Io(io::Error::other("io")).source().is_some());
    assert!(TrashError::InvalidId("x".into()).source().is_none());

    let tmp = common::TempDirectory::new("trash-edges-contract")?;
    let root = tmp.path();
    assert!(move_to_trash(root, "../bad").is_err());
    assert!(move_to_trash(root, "does-not-exist").is_err());
    assert!(restore_from_trash(root, "../bad").is_err());
    assert!(restore_from_trash(root, "missing").is_err());
    assert!(purge_trashed(root, "../bad").is_err());
    assert!(!purge_trashed(root, "missing")?);
    assert_eq!(empty_trash(root)?, 0);

    let corrupt_dir = root.join("trash/bad-entry");
    fs::create_dir_all(&corrupt_dir)?;
    fs::write(corrupt_dir.join("meta.json"), b"{not-json")?;
    assert!(list_trashed(root).is_err());
    fs::remove_file(corrupt_dir.join("meta.json"))?;
    let _ = list_trashed(root);
    tmp.cleanup()?;
    Ok(())
}

#[test]
fn extension_commands_contracts() -> Result<(), Box<dyn std::error::Error>> {
    let tmp = common::TempDirectory::new("ext-cmds-contract")?;
    let root = tmp.path();
    let home = root.join("home");
    let ext_dir = root.join("sample-ext");
    fs::create_dir_all(&home)?;
    fs::create_dir_all(&ext_dir)?;
    fs::write(
        ext_dir.join("manifest.json"),
        serde_json::to_vec(&json!({"manifest_version": 3, "name": "Test Ext", "version": "1.0"}))?,
    )?;

    assert_eq!(extension_commands::installed(root)?.exit, 0);
    assert_eq!(
        extension_commands::defaults(root, "default-list", None, &home)?.exit,
        0
    );
    let ext_str = ext_dir.to_string_lossy().into_owned();
    assert_eq!(
        extension_commands::defaults(root, "default-add", Some(&ext_str), &home)?.exit,
        0
    );
    assert_eq!(
        extension_commands::defaults(root, "default-add", Some(&ext_str), &home)?.exit,
        0
    );
    assert_eq!(
        extension_commands::defaults(root, "default-remove", Some(&ext_str), &home)?.exit,
        0
    );
    assert_ne!(
        extension_commands::defaults(root, "default-remove", Some(&ext_str), &home)?.exit,
        0
    );
    assert!(extension_commands::defaults(root, "bogus", None, &home).is_err());
    assert_ne!(extension_commands::uninstall(root, "nonexistent").exit, 0);
    tmp.cleanup()?;
    Ok(())
}

#[test]
fn camoufox_config_and_geo_contracts() -> Result<(), Box<dyn std::error::Error>> {
    let _ = camoufox_config::host_os();
    for name in ["windows", "macos", "linux"] {
        let os = camoufox_config::parse_os(name)?;
        assert_eq!(camoufox_config::os_name(os), name);
    }
    assert!(camoufox_config::parse_os("beos").is_err());

    let fp = json!({
        "navigator": {
            "userAgent": "Mozilla/5.0 (Windows NT 10.0; rv:135.0) Gecko/20100101 Firefox/135.0",
            "platform": "Win32",
            "hardwareConcurrency": 8
        },
        "screen": {"width": 1920, "height": 1080, "availWidth": 1920, "availHeight": 1040, "colorDepth": 24, "pixelDepth": 24},
        "videoCard": {"vendor": "Google Inc. (Intel)", "renderer": "ANGLE (Intel)"},
        "fonts": ["Arial"]
    });
    let cfg = camoufox_config::from_fpgen(&fp, 138)?;
    assert!(!cfg.is_empty());
    let seed_a = camoufox_config::identity_seed(&cfg, 1);
    let seed_b = camoufox_config::identity_seed(&cfg, 2);
    assert_ne!(seed_a, seed_b);

    let big = "é".repeat(3000);
    let win_chunks = camoufox_config::chunk_environment("CAMOU_CONFIG", &big, true);
    let unix_chunks = camoufox_config::chunk_environment("CAMOU_CONFIG", &big, false);
    assert!(win_chunks.len() > 1);
    assert!(!unix_chunks.is_empty());
    let ascii = camoufox_config::ascii_json(&json!({"hello": "café"}))?;
    assert!(ascii.is_ascii());

    let locales = json!([
        {"locale": "en-US", "probability": 0.7},
        {"locale": "de-DE", "probability": 0.3}
    ]);
    let _ = camoufox_geo::locale_config_at(&locales, 0.1);
    let _ = camoufox_geo::locale_config_at(&locales, 0.9);
    let tmp = common::TempDirectory::new("camoufox-geo-contract")?;
    let paths = camoufox_geo::resource_paths(tmp.path());
    assert!(paths.root.starts_with(tmp.path()));
    let _ = camoufox_geo::firefox_preferences(&cfg);
    tmp.cleanup()?;
    Ok(())
}

#[test]
fn update_http_routes_contracts() -> Result<(), Box<dyn std::error::Error>> {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_time()
        .build()?;
    rt.block_on(async {
        let tmp = common::TempDirectory::new("update-routes-contract")?;
        let app = tokio::time::timeout(
            Duration::from_secs(5),
            router(
                tmp.path().to_path_buf(),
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
        let get_pref = app
            .clone()
            .oneshot(req(Method::GET, "/api/updates/preferences", Body::empty())?)
            .await?;
        assert_eq!(get_pref.status(), StatusCode::OK);

        let put_bad = app
            .clone()
            .oneshot(req(
                Method::PUT,
                "/api/updates/preferences",
                Body::from(r#"{"unknown":true}"#),
            )?)
            .await?;
        assert_eq!(put_bad.status(), StatusCode::BAD_REQUEST);

        let put_ok = app
            .clone()
            .oneshot(req(
                Method::PUT,
                "/api/updates/preferences",
                Body::from(r#"{"app_auto_update":false,"browser_core_auto_update":false,"clean_old_versions_on_update":true}"#),
            )?)
            .await?;
        assert_eq!(put_ok.status(), StatusCode::OK);

        let bad_chan = app
            .clone()
            .oneshot(req(Method::GET, "/api/updates/check?channel=bogus", Body::empty())?)
            .await?;
        assert_eq!(bad_chan.status(), StatusCode::BAD_REQUEST);

        let priv_pref = app
            .oneshot(
                Request::builder()
                    .method(Method::GET)
                    .uri("/api/updates/private-preferences")
                    .body(Body::empty())?,
            )
            .await?;
        assert_eq!(priv_pref.status(), StatusCode::UNAUTHORIZED);

        tmp.cleanup()?;
        Ok::<(), Box<dyn std::error::Error>>(())
    })
}
