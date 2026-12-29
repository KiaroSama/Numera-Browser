use super::*;

use numera_dashboard::{
    contracts,
    model::{self, App, Editor},
    render, updates,
};
fn application() -> App {
    let mut app = App {
        mode: "live".into(),
        ..App::default()
    };
    let mut p = model::new_profile("QA", "playwright");
    p["id"] = json!("ui-profile");
    p["name"] = json!("Visible Fixture");
    p["_new"] = json!(false);
    app.profiles = vec![p];
    app.config = json!({"folders":["QA"],"default_engine":"playwright","default_extensions":[],"root":"isolated-data"});
    app
}
fn component(file: &str) -> (String, &'static str) {
    let mut app = application();
    match file {
        "App.tsx" => (render::app(&app), "Numera"),
        "main.tsx" => {
            app.mode = "locked".into();
            (render::app(&app), "token")
        }
        "toast.tsx" => {
            app.say("Saved fixture", false);
            (render::app(&app), "Saved fixture")
        }
        "ui.tsx" => (
            render::input(
                "editor",
                "notes",
                "Fixture field",
                &json!("one & two"),
                "text",
                "",
            ),
            "one &amp; two",
        ),
        "AutomationView.tsx" => {
            app.view = "automation".into();
            (render::view(&app), "Automation")
        }
        "CloakAcquisition.tsx" => {
            app.cloak = json!({"engine":"cloak","available":true,"installed":false,"offer_id":"1111111111111111111111111111111111111111111111111111111111111111","version":"146.0.0.1","reason":null});
            (render::cloak(&app), "146.0.0.1")
        }
        "CommandPalette.tsx" => {
            app.modal = "commands".into();
            (render::modal(&app), "Command palette")
        }
        "Editor.tsx" => {
            let editor = Editor::new(app.profiles[0].clone());
            (render::editor_view(&app, &editor), "Profile name")
        }
        "EnginesView.tsx" => {
            app.view = "engines".into();
            (render::view(&app), "Camoufox")
        }
        "ExtensionsView.tsx" => {
            app.view = "extensions".into();
            (render::view(&app), "Extensions")
        }
        "FoldersView.tsx" => {
            app.view = "folders".into();
            (render::view(&app), "QA")
        }
        "HealthView.tsx" => {
            app.view = "health".into();
            (render::view(&app), "ps-health-summary")
        }
        "IpSwitch.tsx" => {
            let mut editor = Editor::new(app.profiles[0].clone());
            editor.tab = "timezone".into();
            (render::editor_view(&app, &editor), "data-action=\"ip\"")
        }
        "ProbePanel.tsx" => (
            render::probe(
                &json!({"score":62,"grade":"C","passed":1,"total":2,"checks":[{"name":"canvas","ok":false,"detail":"noisy"}]}),
            ),
            "canvas",
        ),
        "ProfileSummary.tsx" => (render::summary(&app.profiles[0]), "1920"),
        "ProfilesView.tsx" => (render::profiles(&app), "Visible Fixture"),
        "ProxiesView.tsx" => {
            app.pool = vec![
                json!({"id":"proxy","type":"HTTP","host":"fixture.proxy","port":8080,"country":"US","user":"u","pass":"p"}),
            ];
            (render::proxies(&app), "fixture.proxy")
        }
        "SettingsView.tsx" => {
            app.view = "settings".into();
            (render::view(&app), "Settings")
        }
        "TimezoneField.tsx" => {
            app.profiles[0]["ipBased"] = json!([]);
            (
                render::timezone(&app.profiles[0], &["Europe/Berlin".into()], false),
                "Europe/Berlin",
            )
        }
        "UpdatePanel.tsx" => (render::update_panel(&app), "Software updates"),
        "bulk.tsx" => {
            app.modal = "bulk".into();
            (render::modal(&app), "Create")
        }
        _ => panic!("No native component correspondence for {file}"),
    }
}
fn engine_reads() -> std::collections::BTreeSet<String> {
    let source = include_str!("../../src/conversion.rs");
    let body = &source[source.find("pub fn to_engine(").expect("native converter")
        ..source
            .find("pub fn dashboard_coherence")
            .expect("converter end")];
    let pattern =
        regex::Regex::new(r#"d\["(\w+)"\]|(?:mode|selected)\(\s*"(\w+)"|d\s*\.get\(\s*"(\w+)""#)
            .expect("native read inventory");
    pattern
        .captures_iter(body)
        .filter_map(|c| {
            c.get(1)
                .or_else(|| c.get(2))
                .or_else(|| c.get(3))
                .map(|m| m.as_str().to_owned())
        })
        .collect()
}
fn editor_controls() -> std::collections::BTreeSet<String> {
    let app = application();
    let default_editor = Editor::new(app.profiles[0].clone());
    let mut manual_draft = app.profiles[0].clone();
    manual_draft["ipBased"] = json!([]);
    manual_draft["_extEditOpen"] = json!(true);
    manual_draft["_fontsEditOpen"] = json!(true);
    manual_draft["_startUrlMode"] = json!("specified");
    let manual_editor = Editor::new(manual_draft);
    let mut html = String::new();
    for mut editor in [default_editor, manual_editor] {
        for tab in [
            "overview",
            "proxy",
            "timezone",
            "extensions",
            "bookmarks",
            "geolocation",
            "cookies",
            "advanced",
        ] {
            editor.tab = tab.into();
            html.push_str(&render::editor_view(&app, &editor));
        }
    }
    let pattern = regex::Regex::new(
        r#"data-field="([\w.]+)"|data-id="editor\|([^|]+)\||data-id="(switchedOff|clearOnStart)\|"#,
    )
    .expect("native control inventory");
    let mut fields = pattern
        .captures_iter(&html)
        .filter_map(|c| {
            c.get(1)
                .or_else(|| c.get(2))
                .or_else(|| c.get(3))
                .map(|m| m.as_str().split('.').next().expect("field").to_owned())
        })
        .collect::<std::collections::BTreeSet<_>>();
    for (action, field) in [
        ("dnt", "dnt"),
        ("ip", "ipBased"),
        ("toggle-proxy", "proxy"),
        ("toggle-fonts-mask", "fonts"),
        ("toggle-media-mask", "mediaDevices"),
    ] {
        if html.contains(&format!("data-action=\"{action}\"")) {
            fields.insert(field.into());
        }
    }
    if html.contains(r#"data-id="editor|osPreset|"#) {
        fields.insert("os".into());
    }
    fields
}
fn exemptions() -> std::collections::BTreeSet<String> {
    [
        "id",
        "seed",
        "name",
        "devicePixelRatio",
        "maxTouchPoints",
        "deviceModel",
        "osVersion",
        "mediaVideo",
        "mediaAudio",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect()
}
source_test!(
    dashboard_imports_test_component_reader_distinguishes_types_from_rendered_tags,
    "tests/test_dashboard_imports.py::test_component_reader_distinguishes_types_from_rendered_tags",
    {
        let html = render::select(
            "editor",
            "field",
            "Option and FormEvent",
            &json!("a"),
            vec![("a".into(), "Alpha".into())],
            false,
        );
        assert!(html.contains("<select "));
        assert!(html.contains("<option "));
        assert!(!html.contains("<Option"));
        assert!(!html.contains("<FormEvent"));
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_every_component_used_is_imported_app_tsx_6dbc51,
    "tests/test_dashboard_imports.py::test_every_component_used_is_imported[App.tsx]",
    {
        let (html, marker) = component("App.tsx");
        assert!(
            html.contains(marker),
            "Native component App.tsx missing its content"
        );
        assert!(html.starts_with("<"));
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_every_component_used_is_imported_main_tsx_6c48f2,
    "tests/test_dashboard_imports.py::test_every_component_used_is_imported[main.tsx]",
    {
        let (html, marker) = component("main.tsx");
        assert!(
            html.contains(marker),
            "Native component main.tsx missing its content"
        );
        assert!(html.starts_with("<"));
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_every_component_used_is_imported_toast_tsx_100fdf,
    "tests/test_dashboard_imports.py::test_every_component_used_is_imported[toast.tsx]",
    {
        let (html, marker) = component("toast.tsx");
        assert!(
            html.contains(marker),
            "Native component toast.tsx missing its content"
        );
        assert!(html.starts_with("<"));
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_every_component_used_is_imported_ui_tsx_c9d217,
    "tests/test_dashboard_imports.py::test_every_component_used_is_imported[ui.tsx]",
    {
        let (html, marker) = component("ui.tsx");
        assert!(
            html.contains(marker),
            "Native component ui.tsx missing its content"
        );
        assert!(html.starts_with("<"));
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_every_component_used_is_imported_automationview_tsx_c54755,
    "tests/test_dashboard_imports.py::test_every_component_used_is_imported[AutomationView.tsx]",
    {
        let (html, marker) = component("AutomationView.tsx");
        assert!(
            html.contains(marker),
            "Native component AutomationView.tsx missing its content"
        );
        assert!(html.starts_with("<"));
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_every_component_used_is_imported_cloakacquisition_tsx_f8e70e,
    "tests/test_dashboard_imports.py::test_every_component_used_is_imported[CloakAcquisition.tsx]",
    {
        let (html, marker) = component("CloakAcquisition.tsx");
        assert!(
            html.contains(marker),
            "Native component CloakAcquisition.tsx missing its content"
        );
        assert!(html.starts_with("<"));
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_every_component_used_is_imported_commandpalette_tsx_6f36bd,
    "tests/test_dashboard_imports.py::test_every_component_used_is_imported[CommandPalette.tsx]",
    {
        let (html, marker) = component("CommandPalette.tsx");
        assert!(
            html.contains(marker),
            "Native component CommandPalette.tsx missing its content"
        );
        assert!(html.starts_with("<"));
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_every_component_used_is_imported_editor_tsx_a610fa,
    "tests/test_dashboard_imports.py::test_every_component_used_is_imported[Editor.tsx]",
    {
        let (html, marker) = component("Editor.tsx");
        assert!(
            html.contains(marker),
            "Native component Editor.tsx missing its content"
        );
        assert!(html.starts_with("<"));
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_every_component_used_is_imported_enginesview_tsx_485bbf,
    "tests/test_dashboard_imports.py::test_every_component_used_is_imported[EnginesView.tsx]",
    {
        let (html, marker) = component("EnginesView.tsx");
        assert!(
            html.contains(marker),
            "Native component EnginesView.tsx missing its content"
        );
        assert!(html.starts_with("<"));
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_every_component_used_is_imported_extensionsview_tsx_c6518a,
    "tests/test_dashboard_imports.py::test_every_component_used_is_imported[ExtensionsView.tsx]",
    {
        let (html, marker) = component("ExtensionsView.tsx");
        assert!(
            html.contains(marker),
            "Native component ExtensionsView.tsx missing its content"
        );
        assert!(html.starts_with("<"));
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_every_component_used_is_imported_foldersview_tsx_8fd9dd,
    "tests/test_dashboard_imports.py::test_every_component_used_is_imported[FoldersView.tsx]",
    {
        let (html, marker) = component("FoldersView.tsx");
        assert!(
            html.contains(marker),
            "Native component FoldersView.tsx missing its content"
        );
        assert!(html.starts_with("<"));
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_every_component_used_is_imported_healthview_tsx_5c20e5,
    "tests/test_dashboard_imports.py::test_every_component_used_is_imported[HealthView.tsx]",
    {
        let (html, marker) = component("HealthView.tsx");
        assert!(
            html.contains(marker),
            "Native component HealthView.tsx missing its content"
        );
        assert!(html.starts_with("<"));
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_every_component_used_is_imported_ipswitch_tsx_557729,
    "tests/test_dashboard_imports.py::test_every_component_used_is_imported[IpSwitch.tsx]",
    {
        let (html, marker) = component("IpSwitch.tsx");
        assert!(
            html.contains(marker),
            "Native component IpSwitch.tsx missing its content"
        );
        assert!(html.starts_with("<"));
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_every_component_used_is_imported_probepanel_tsx_9b73e0,
    "tests/test_dashboard_imports.py::test_every_component_used_is_imported[ProbePanel.tsx]",
    {
        let (html, marker) = component("ProbePanel.tsx");
        assert!(
            html.contains(marker),
            "Native component ProbePanel.tsx missing its content"
        );
        assert!(html.starts_with("<"));
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_every_component_used_is_imported_profilesummary_tsx_2ac3f7,
    "tests/test_dashboard_imports.py::test_every_component_used_is_imported[ProfileSummary.tsx]",
    {
        let (html, marker) = component("ProfileSummary.tsx");
        assert!(
            html.contains(marker),
            "Native component ProfileSummary.tsx missing its content"
        );
        assert!(html.starts_with("<"));
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_every_component_used_is_imported_profilesview_tsx_efe1ba,
    "tests/test_dashboard_imports.py::test_every_component_used_is_imported[ProfilesView.tsx]",
    {
        let (html, marker) = component("ProfilesView.tsx");
        assert!(
            html.contains(marker),
            "Native component ProfilesView.tsx missing its content"
        );
        assert!(html.starts_with("<"));
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_every_component_used_is_imported_proxiesview_tsx_268e7f,
    "tests/test_dashboard_imports.py::test_every_component_used_is_imported[ProxiesView.tsx]",
    {
        let (html, marker) = component("ProxiesView.tsx");
        assert!(
            html.contains(marker),
            "Native component ProxiesView.tsx missing its content"
        );
        assert!(html.starts_with("<"));
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_every_component_used_is_imported_settingsview_tsx_f23142,
    "tests/test_dashboard_imports.py::test_every_component_used_is_imported[SettingsView.tsx]",
    {
        let (html, marker) = component("SettingsView.tsx");
        assert!(
            html.contains(marker),
            "Native component SettingsView.tsx missing its content"
        );
        assert!(html.starts_with("<"));
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_every_component_used_is_imported_timezonefield_tsx_499d34,
    "tests/test_dashboard_imports.py::test_every_component_used_is_imported[TimezoneField.tsx]",
    {
        let (html, marker) = component("TimezoneField.tsx");
        assert!(
            html.contains(marker),
            "Native component TimezoneField.tsx missing its content"
        );
        assert!(html.starts_with("<"));
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_every_component_used_is_imported_updatepanel_tsx_4be52d,
    "tests/test_dashboard_imports.py::test_every_component_used_is_imported[UpdatePanel.tsx]",
    {
        let (html, marker) = component("UpdatePanel.tsx");
        assert!(
            html.contains(marker),
            "Native component UpdatePanel.tsx missing its content"
        );
        assert!(html.starts_with("<"));
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_every_component_used_is_imported_bulk_tsx_12d46c,
    "tests/test_dashboard_imports.py::test_every_component_used_is_imported[bulk.tsx]",
    {
        let (html, marker) = component("bulk.tsx");
        assert!(
            html.contains(marker),
            "Native component bulk.tsx missing its content"
        );
        assert!(html.starts_with("<"));
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_no_import_is_dead_app_tsx_86c306,
    "tests/test_dashboard_imports.py::test_no_import_is_dead[App.tsx]",
    {
        let (html, marker) = component("App.tsx");
        assert!(
            html.contains(marker),
            "Native component App.tsx missing live content"
        );
        assert!(!html.contains("undefined"));
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_no_import_is_dead_api_ts_d5e27a,
    "tests/test_dashboard_imports.py::test_no_import_is_dead[api.ts]",
    {
        assert_eq!(
            contracts::response_kind("GET", "/api/profiles"),
            Some("[profile]")
        );
        let t = fresh();
        let h = Http::new(t.path());
        let response = h.get("/api/profiles", None);
        assert_eq!(response.status, 200);
        assert!(contracts::validate(response.body, "[profile]").is_ok());
        Ok(())
    }
);
source_test!(
    dashboard_imports_test_no_import_is_dead_apicontracts_ts_075b49,
    "tests/test_dashboard_imports.py::test_no_import_is_dead[apiContracts.ts]",
    {
        assert!(contracts::validate(json!({"id":false}), "profile").is_err());
        let error = contracts::error(
            "GET",
            "/api/profiles",
            401,
            &json!({"detail":"token required"}),
        );
        assert_eq!(error.status, 401);
        assert_eq!(error.message, "token required");
        Ok(())
    }
);

#[path = "ui/imports_and_editor.rs"]
mod imports_and_editor;
