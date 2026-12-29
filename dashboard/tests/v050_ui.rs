#![cfg(not(target_arch = "wasm32"))]

use numera_dashboard::{
    model::{App, local_audit, new_profile},
    render,
};
use serde_json::json;

fn srgb_luminance(hex: &str) -> f64 {
    let hex = hex.trim_start_matches('#');
    let parse = |range: std::ops::Range<usize>| -> f64 {
        let v = u8::from_str_radix(&hex[range], 16).unwrap_or(0) as f64 / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * parse(0..2) + 0.7152 * parse(2..4) + 0.0722 * parse(4..6)
}

fn contrast(fg: &str, bg: &str) -> f64 {
    let (l1, l2) = (srgb_luminance(fg), srgb_luminance(bg));
    (l1.max(l2) + 0.05) / (l1.min(l2) + 0.05)
}

#[test]
fn storage_caches_card_shows_measured_size_and_clean_button() {
    let mut app = App {
        mode: "live".into(),
        view: "settings".into(),
        cache_inventory: json!({
            "total_reclaimable_bytes": 15728640,
            "formatted_size": "15.0 MB",
            "categories": [
                {"id": "temp_staging", "label": "Temporary staging & cache files", "bytes": 15728640, "item_count": 3}
            ]
        }),
        ..App::default()
    };
    let html = render::app(&app);
    assert!(html.contains("Storage &amp; stale caches"));
    assert!(html.contains("15.0 MB"));
    assert!(html.contains("data-action=\"cache-clean\""));
    assert!(html.contains("data-action=\"cache-refresh\""));
    app.cache_inventory =
        json!({"total_reclaimable_bytes": 0, "formatted_size": "0 B", "categories": []});
    let empty_html = render::app(&app);
    assert!(empty_html.contains("0 B"));
}

#[test]
fn gologin_saturn_tokens_meet_wcag_aa_contrast() {
    let app_css = include_str!("../assets/app.css");
    let v050_css = include_str!("../assets/v050.css");
    let gl_base_css = include_str!("../assets/gl-base.css");
    let gl_editor_css = include_str!("../assets/gl-editor.css");
    let splash = include_str!("../../desktop/ui/index.html");
    for token in [
        "--bg-rail: #191a24",
        "--bg-0: #1e1f2b",
        "--bg-1: #232433",
        "--bg-2: #2c2d3d",
        "--bd-1: #323446",
        "--tx-1: #f1f2f6",
        "--tx-2: #b4b7c9",
        "--tx-3: #9499b3",
        "--violet: #a599ff",
        "--violetDeep: #6d5ce8",
        "--mint: #2fd69b",
        "--amber: #f5b942",
        "--red: #ff7070",
        "--gl-titlebar: #191a23",
        "--gl-drawer: #2c2d3d",
        "--gl-cta: #6d5ce8",
        "--bg-rail: #fafafa",
        "--bg-0: #ffffff",
        "--bg-1: #ffffff",
        "--tx-1: #181a24",
        "--tx-2: #4b5063",
        "--tx-3: #5c6278",
        "--violet: #5b46e5",
        "--mint: #0b7863",
        "--amber: #7a5200",
        "--red: #c62828",
        "--gl-titlebar: #f9f9fa",
        "--gl-drawer: #f6f6f6",
        "--gl-cta: #5b46e5",
    ] {
        assert!(app_css.contains(token), "Missing token: {token}");
    }
    assert!(app_css.contains("html[data-theme-sweep=\"ltr\"]::view-transition-new(root)"));
    assert!(app_css.contains("html[data-theme-sweep=\"rtl\"]::view-transition-new(root)"));
    assert!(!app_css.contains("max-width: 1500px"));
    assert!(v050_css.contains("@media (prefers-reduced-motion: reduce)"));
    assert!(v050_css.contains("tabular-nums"));
    assert!(gl_base_css.contains(".gl-side-add"));
    assert!(gl_base_css.contains("@font-face"));
    assert!(gl_editor_css.contains(".gl-summary-card"));
    assert!(splash.contains("#1e1f2b") && splash.contains("#191a23") && splash.contains("#6d5ce8"));

    // Verify >= 4.5:1 WCAG 2.2 AA contrast on dark and light GoLogin Saturn purple panels
    for (fg, bg) in [
        ("#f1f2f6", "#1e1f2b"),
        ("#f1f2f6", "#232433"),
        ("#f1f2f6", "#2c2d3d"),
        ("#b4b7c9", "#1e1f2b"),
        ("#b4b7c9", "#232433"),
        ("#b4b7c9", "#2c2d3d"),
        ("#9499b3", "#1e1f2b"),
        ("#9499b3", "#232433"),
        ("#a599ff", "#1e1f2b"),
        ("#a599ff", "#232433"),
        ("#a599ff", "#2c2d3d"),
        ("#2fd69b", "#232433"),
        ("#f5b942", "#232433"),
        ("#ff7070", "#232433"),
        ("#ffffff", "#6d5ce8"),
        ("#181a24", "#ffffff"),
        ("#4b5063", "#ffffff"),
        ("#5c6278", "#ffffff"),
        ("#5b46e5", "#ffffff"),
        ("#5b46e5", "#f6f6f6"),
        ("#0b7863", "#ffffff"),
        ("#7a5200", "#ffffff"),
        ("#c62828", "#ffffff"),
        ("#ffffff", "#5b46e5"),
    ] {
        let ratio = contrast(fg, bg);
        assert!(ratio >= 4.5, "Low contrast {ratio:.2}:1 for {fg} on {bg}");
    }
}

#[test]
fn titlebar_has_no_logo_and_add_profile_lives_in_sidebar() {
    let a = App {
        view: "profiles".into(),
        ..App::default()
    };
    let html = render::app(&a);
    assert!(!html.contains("gl-tb-logo"));
    assert!(html.contains(r#"class="gl-split-btn gl-side-add""#));
    assert!(html.contains(r#"<span class="gl-add-label">Add profile</span>"#));
}

#[test]
fn scrapling_metadata_renders_human_readable_values() {
    let a = App {
        view: "engines".into(),
        mode: "live".into(),
        scrapling: Ok(json!({
            "health": "missing",
            "available": false,
            "capabilities": {
                "cdp_attach_engines": ["playwright", "patchright", "cloak"],
                "cdp_attach_runtime_ready": false
            }
        })),
        ..App::default()
    };
    let html = render::view(&a);
    assert!(html.contains("Missing (not installed)"));
    assert!(html.contains("Playwright, Patchright, Cloak"));
    assert!(html.contains("Not ready"));
    assert!(!html.contains(r#"["playwright","patchright","cloak"]"#));
}

#[test]
fn landmarks_skip_link_and_single_h1_per_view() {
    for view_id in [
        "profiles",
        "health",
        "engines",
        "extensions",
        "proxies",
        "folders",
        "automation",
        "workflows",
        "settings",
        "help",
    ] {
        let a = App {
            view: view_id.into(),
            ..App::default()
        };
        let html = render::app(&a);
        assert!(html.contains(r##"class="ps-skip-link" href="#main-content""##));
        assert!(html.contains(r#"<header class="gl-titlebar""#));
        assert!(html.contains(r#"<nav class="ps-nav" aria-label="Primary navigation">"#));
        assert!(html.contains(r#"<main id="main-content" tabindex="-1">"#));
        assert!(html.contains(&format!(r#"data-id="{view_id}" aria-current="page""#)));
        assert_eq!(
            html.matches("<h1").count(),
            1,
            "Expected single <h1> on view {view_id}"
        );
    }
}

#[test]
fn command_palette_uses_accessible_combobox_and_search_results() {
    let a = App {
        modal: "commands".into(),
        command: "alpha".into(),
        search_query_sent: "alpha".into(),
        search_results: Some(json!({
            "query": "alpha",
            "profiles": [{"id": "p-alpha", "name": "Alpha Remote"}],
            "proxies": [{"id": "px-1", "label": "US-East-1", "host": "198.51.100.1"}],
            "commands": [{"id": "open-trash", "label": "Open Trash Bin"}]
        })),
        ..App::default()
    };
    let html = render::modal(&a);
    assert!(html.contains(r#"role="dialog" aria-modal="true" aria-label="Command palette""#));
    assert!(html.contains(r#"role="combobox" aria-label="Search commands, profiles, and proxies" aria-expanded="true" aria-controls="command-listbox""#));
    assert!(html.contains(r#"aria-activedescendant="cmd-opt-0""#));
    assert!(html.contains(r#"role="listbox""#));
    assert!(html.contains(r#"role="option" aria-selected="true""#));
    assert!(html.contains("Open Alpha Remote"));
    assert!(html.contains("Audit Alpha Remote"));
    assert!(html.contains("Proxy: US-East-1"));
}

#[test]
fn profile_audit_pills_and_drawer_show_findings_read_only() {
    let mut bad = new_profile("Ads", "playwright");
    bad["id"] = json!("bad-1");
    bad["name"] = json!("Broken GPU");
    bad["os"] = json!("Windows");
    bad["webglRenderer"] = json!("ANGLE (Apple M1, OpenGL 4.1)");
    bad["timezone"] = json!("Europe/Berlin");
    bad["proxy"] = json!({"type":"HTTP","host":"198.51.100.2","port":"8080","country":"DE"});

    let report = local_audit(&bad);
    assert_eq!(report["grade"], "risk");
    assert!(report["score"].as_u64().unwrap_or(100) < 60);

    let mut a = App {
        profiles: vec![bad],
        audit_target: "bad-1".into(),
        profile_columns: vec!["audit".into()],
        ..App::default()
    };
    let list_html = render::profiles(&a);
    assert!(list_html.contains("ps-audit-pill risk"));
    assert!(list_html.contains("Risk"));
    assert!(list_html.contains(r#"data-action="audit-profile""#));

    a.audits.insert("bad-1".into(), report);
    let app_html = render::app(&a);
    assert!(app_html.contains(r#"class="ps-audit-drawer" role="dialog" aria-modal="true""#));
    assert!(
        app_html.contains("Read-only check. Never changes profile data or launches a browser.")
    );
    assert!(app_html.contains("GPU renderer does not match Windows."));
    assert!(app_html.contains("Suggestion:"));
}

#[test]
fn trash_tab_renders_entries_actions_and_errors() {
    let mut a = App {
        profile_tab: "trash".into(),
        trash: vec![json!({
            "profile_id": "t-1",
            "name": "Archived Profile",
            "deleted_at": "2026-12-23T18:00:00Z",
            "has_vault_secret": true
        })],
        trash_error: "Simulated trash warning".into(),
        ..App::default()
    };
    let html = render::profiles(&a);
    assert!(html.contains(r#"<nav class="ps-view-tabs gl-pill-tabs" aria-label="Profile lists">"#));
    assert!(html.contains(r#"aria-current="page""#));
    assert!(html.contains("Archived Profile"));
    assert!(html.contains("Vault secret preserved"));
    assert!(html.contains(r#"data-action="restore-profile" data-id="t-1""#));
    assert!(html.contains(r#"data-action="purge-profile" data-id="t-1""#));
    assert!(html.contains(r#"data-action="empty-trash""#));
    assert!(html.contains(r#"role="alert""#));

    a.trash.clear();
    a.trash_error.clear();
    let empty = render::profiles(&a);
    assert!(empty.contains("Trash is empty."));

    a.trash_loading = true;
    let loading = render::profiles(&a);
    assert!(loading.contains("Loading trash…"));
    assert!(!loading.contains("Trash is empty."));
}

#[test]
fn scrapling_missing_status_does_not_claim_v054_or_supported_chips() {
    let a = App {
        view: "engines".into(),
        mode: "live".into(),
        scrapling: Ok(json!({
            "health": "missing",
            "active_version": "",
            "available": false,
            "capabilities": {}
        })),
        ..App::default()
    };
    let html = render::view(&a);
    assert!(!html.contains("v0.5.4"));
    assert!(!html.contains("ps-cap-chip on"));
}

#[test]
fn cache_clean_button_is_disabled_before_scan() {
    let a = App {
        mode: "live".into(),
        view: "settings".into(),
        ..App::default()
    };
    let html = render::app(&a);
    assert!(html.contains("Scan cache size before cleaning."));
    assert!(html.contains(r#"data-action="cache-clean" data-id="" disabled"#));
}

#[test]
fn scrapling_054_controls_and_capability_chips_render() {
    let a = App {
        view: "engines".into(),
        mode: "live".into(),
        scrapling: Ok(json!({
            "health": "healthy",
            "active_version": "0.5.4",
            "auto_update": false,
            "available": true,
            "capabilities": {
                "cdp_attach_engines": ["playwright"],
                "cdp_attach_runtime_ready": true,
                "internal_ip_guard": true,
                "msgspec_no_orjson": true,
                "pierce_shadow": true,
                "load_dom": true
            }
        })),
        ..App::default()
    };
    let html = render::view(&a);
    assert!(html.contains("Pierce open Shadow DOM"));
    assert!(html.contains("Wait for full load"));
    assert!(html.contains(r#"data-id="extract_pierce_shadow""#));
    assert!(html.contains(r#"data-id="extract_load_dom""#));
    assert!(html.contains("internal_ip_guard"));
    assert!(html.contains("msgspec_no_orjson"));
    assert!(html.contains("v0.5.4"));
}

#[test]
fn help_donate_preserves_all_eight_wallets() {
    let a = App {
        view: "help".into(),
        ..App::default()
    };
    let html = render::view(&a);
    assert_eq!(html.matches("data-action=\"copy-text\"").count(), 8);
    assert!(html.contains("Support &amp; Donate"));
    assert!(html.contains("bc1qmth5m03pu5hujw5xw5jmywam3jj3sqwqupesdt"));
    assert!(html.contains("7B2wkczUjmkDhETwQuknBL8sUsbuV7nErxc317TmQuwR"));
}

#[test]
fn editor_renders_single_summary_aside_without_nesting() {
    let a = App::default();
    let p = new_profile("", "playwright");
    let ed = numera_dashboard::model::Editor::new(p);
    let html = render::editor_view(&a, &ed);
    assert_eq!(html.matches(r#"<aside class="ps-summary"#).count(), 1);
    assert_eq!(html.matches("</aside>").count(), 1);
    assert!(html.contains(r#"aria-label="Profile summary""#));
    assert!(html.contains("Fingerprint coherence"));
}

#[test]
fn fast_path_filtered_and_summary_benchmark() {
    let mut profiles = Vec::with_capacity(500);
    for i in 0..500 {
        let mut p = new_profile(if i % 2 == 0 { "Ads" } else { "Shop" }, "playwright");
        p["id"] = json!(format!("p-{i:04}"));
        p["name"] = json!(format!("Profile {i}"));
        p["tags"] = json!(["team-a", "priority", "region-us"]);
        profiles.push(p);
    }
    let a = App {
        folder: "All profiles".into(),
        profiles,
        ..App::default()
    };
    let start = std::time::Instant::now();
    for _ in 0..200 {
        assert_eq!(a.filtered().len(), 500);
    }
    let filter_us = start.elapsed().as_micros();
    let start_sum = std::time::Instant::now();
    for _ in 0..200 {
        let s = render::summary(&a.profiles[0]);
        assert!(!s.is_empty());
    }
    let sum_us = start_sum.elapsed().as_micros();
    eprintln!(
        "BENCH v0.9.3: filtered(500x200)={filter_us}us ({:.1}us/call), summary(200)={sum_us}us ({:.1}us/call)",
        filter_us as f64 / 200.0,
        sum_us as f64 / 200.0
    );
    assert!(filter_us < 2_000_000);
    assert!(sum_us < 2_000_000);
}

#[test]
fn v093_gologin_3h_parity_gaps_are_closed() {
    let gl_base_css = include_str!("../assets/gl-base.css");
    assert!(gl_base_css.contains("--gl-tb-h: 38px;"));
    assert!(gl_base_css.contains("--panel-border: #2e3044;"));

    let mut p = new_profile("Ads", "playwright");
    p["id"] = json!("p-1");
    p["name"] = json!("Paypal BE");
    let mut a = App {
        profiles: vec![p],
        row_menu_profile: "p-1".into(),
        ..App::default()
    };
    let list_html = render::profiles(&a);
    assert!(list_html.contains(r#"class="gl-name-actions""#));
    assert!(list_html.contains(r#"title="Open quick profile settings""#));
    assert!(!list_html.contains(r#"class="gl-col-actions""#));
    assert!(list_html.contains(r#"class="gl-col-status""#));
    assert!(!list_html.contains(r#"class="gl-col-ptype""#));
    assert!(list_html.contains(r#"class="gl-row-menu-sep""#));

    a.profile_columns = vec!["proxyType".into()];
    let with_ptype = render::profiles(&a);
    assert!(with_ptype.contains(">Proxy Type</th>"));

    a.drawer_profile = "p-1".into();
    let drawer_html = render::app(&a);
    assert!(drawer_html.contains(r#"data-action="drawer-edit" data-id="note""#));
    assert!(!drawer_html.contains(r#"data-action="drawer-save-note""#));
    a.form["drawerEdit"] = json!("note");
    let drawer_edit_html = render::app(&a);
    assert!(drawer_edit_html.contains(r#"data-action="drawer-save-note""#));
    assert!(drawer_edit_html.contains(r#"data-action="drawer-cancel-edit""#));

    a.drawer_profile.clear();
    a.view = "settings".into();
    a.settings_tab = "default-profile".into();
    let set_def = render::app(&a);
    assert!(set_def.contains(r#"id="set-defaults""#));
    assert!(!set_def.contains(r#"id="set-overview""#));
    assert!(!set_def.contains(r#"id="set-api""#));
    assert!(set_def.contains(r#"data-action="default-os-pill""#));
    assert!(set_def.contains("Minimal screen resolution"));
    assert!(set_def.contains("Maximum screen resolution"));
    assert!(set_def.contains("Profile name template"));
    assert!(set_def.contains(r#"class="gl-toggle-stack""#));

    a.settings_tab = "api".into();
    let set_api = render::app(&a);
    assert!(set_api.contains("API · REST"));
    assert!(set_api.contains("MCP · stdio"));
    assert!(set_api.contains("OpenAPI · /api/openapi.json"));
    assert!(!set_api.contains(r#"id="set-defaults""#));
}
