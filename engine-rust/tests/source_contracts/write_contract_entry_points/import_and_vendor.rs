use super::*;

source_test!(
    c000_a_bad_entry_after_the_first_still_refuses_the_whole_import,
    "tests/test_write_contract_entry_points.py::test_a_bad_entry_after_the_first_still_refuses_the_whole_import[numeric name]",
    {
        vendor_refused(
            Value::Object(serde_json::Map::from_iter([("name".into(), json!(123))])),
            "name",
            Some(2),
        );
    }
);
source_test!(
    c001_a_bad_entry_after_the_first_still_refuses_the_whole_import,
    "tests/test_write_contract_entry_points.py::test_a_bad_entry_after_the_first_still_refuses_the_whole_import[list name]",
    {
        vendor_refused(
            Value::Object(serde_json::Map::from_iter([(
                "name".into(),
                Value::Array(vec![json!("a")]),
            )])),
            "name",
            Some(2),
        );
    }
);
source_test!(
    c002_a_bad_entry_after_the_first_still_refuses_the_whole_import,
    "tests/test_write_contract_entry_points.py::test_a_bad_entry_after_the_first_still_refuses_the_whole_import[numeric notes]",
    {
        vendor_refused(
            Value::Object(serde_json::Map::from_iter([
                ("name".into(), json!("ok")),
                ("notes".into(), json!(5)),
            ])),
            "notes",
            Some(2),
        );
    }
);
source_test!(
    c003_a_bad_entry_after_the_first_still_refuses_the_whole_import,
    "tests/test_write_contract_entry_points.py::test_a_bad_entry_after_the_first_still_refuses_the_whole_import[object timezone]",
    {
        vendor_refused(
            Value::Object(serde_json::Map::from_iter([
                ("name".into(), json!("ok")),
                (
                    "timezone".into(),
                    Value::Object(serde_json::Map::from_iter([(
                        "zone".into(),
                        json!("Europe/Berlin"),
                    )])),
                ),
            ])),
            "timezone",
            Some(2),
        );
    }
);
source_test!(
    c004_a_bad_entry_after_the_first_still_refuses_the_whole_import,
    "tests/test_write_contract_entry_points.py::test_a_bad_entry_after_the_first_still_refuses_the_whole_import[numeric webgl vendor]",
    {
        vendor_refused(
            Value::Object(serde_json::Map::from_iter([
                ("name".into(), json!("ok")),
                ("webgl_vendor".into(), json!(7)),
            ])),
            "webglVendor",
            Some(2),
        );
    }
);
source_test!(
    c005_a_bad_entry_after_the_first_still_refuses_the_whole_import,
    "tests/test_write_contract_entry_points.py::test_a_bad_entry_after_the_first_still_refuses_the_whole_import[object in the tag list]",
    {
        vendor_refused(
            Value::Object(serde_json::Map::from_iter([
                ("name".into(), json!("ok")),
                (
                    "tags".into(),
                    Value::Array(vec![
                        Value::Object(serde_json::Map::from_iter([])),
                        json!("fine"),
                    ]),
                ),
            ])),
            "tags",
            Some(2),
        );
    }
);
source_test!(
    c006_a_bad_entry_after_the_first_still_refuses_the_whole_import,
    "tests/test_write_contract_entry_points.py::test_a_bad_entry_after_the_first_still_refuses_the_whole_import[number in the tag list]",
    {
        vendor_refused(
            Value::Object(serde_json::Map::from_iter([
                ("name".into(), json!("ok")),
                ("tags".into(), Value::Array(vec![json!("fine"), json!(17)])),
            ])),
            "tags",
            Some(2),
        );
    }
);
source_test!(
    c007_a_bad_entry_after_the_first_still_refuses_the_whole_import,
    "tests/test_write_contract_entry_points.py::test_a_bad_entry_after_the_first_still_refuses_the_whole_import[object proxy user]",
    {
        vendor_refused(
            Value::Object(serde_json::Map::from_iter([
                ("name".into(), json!("ok")),
                (
                    "proxy".into(),
                    Value::Object(serde_json::Map::from_iter([
                        ("type".into(), json!("http")),
                        ("host".into(), json!("1.2.3.4")),
                        ("port".into(), json!(8080)),
                        (
                            "user".into(),
                            Value::Object(serde_json::Map::from_iter([("k".into(), json!(1))])),
                        ),
                    ])),
                ),
            ])),
            "proxy",
            Some(2),
        );
    }
);
source_test!(
    c008_a_bad_entry_after_the_first_still_refuses_the_whole_import,
    "tests/test_write_contract_entry_points.py::test_a_bad_entry_after_the_first_still_refuses_the_whole_import[list proxy country]",
    {
        vendor_refused(
            Value::Object(serde_json::Map::from_iter([
                ("name".into(), json!("ok")),
                (
                    "proxy".into(),
                    Value::Object(serde_json::Map::from_iter([
                        ("type".into(), json!("http")),
                        ("host".into(), json!("1.2.3.4")),
                        ("port".into(), json!(8080)),
                        ("country".into(), Value::Array(vec![json!(1)])),
                    ])),
                ),
            ])),
            "proxy",
            Some(2),
        );
    }
);
source_test!(
    c000_a_vendor_value_the_importer_cannot_read_is_never_a_traceback,
    "tests/test_write_contract_entry_points.py::test_a_vendor_value_the_importer_cannot_read_is_never_a_traceback[tag list that is not a list]",
    {
        vendor_unreadable(Value::Object(serde_json::Map::from_iter([
            ("name".into(), json!("ok")),
            ("tags".into(), json!(17)),
        ])));
    }
);
source_test!(
    c001_a_vendor_value_the_importer_cannot_read_is_never_a_traceback,
    "tests/test_write_contract_entry_points.py::test_a_vendor_value_the_importer_cannot_read_is_never_a_traceback[user agent that is not text]",
    {
        vendor_unreadable(Value::Object(serde_json::Map::from_iter([
            ("name".into(), json!("ok")),
            ("userAgent".into(), json!(99)),
        ])));
    }
);
source_test!(
    c002_a_vendor_value_the_importer_cannot_read_is_never_a_traceback,
    "tests/test_write_contract_entry_points.py::test_a_vendor_value_the_importer_cannot_read_is_never_a_traceback[language that is not text]",
    {
        vendor_unreadable(Value::Object(serde_json::Map::from_iter([
            ("name".into(), json!("ok")),
            (
                "language".into(),
                Value::Object(serde_json::Map::from_iter([(
                    "code".into(),
                    json!("en-US"),
                )])),
            ),
        ])));
    }
);
source_test!(
    c000_every_imported_profile_passes_the_same_schema_a_created_one_does,
    "tests/test_write_contract_entry_points.py::test_every_imported_profile_passes_the_same_schema_a_created_one_does",
    {
        let tmp = common::TempDirectory::new("contract-import-schema").expect("root");
        let (s, v) = http(
            tmp.path(),
            "POST",
            "/api/profiles/import",
            importing(
                json!([{"name":"gologin one","os":"Windows","tags":"ads, client","navigator":{"userAgent":"Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/128.0.0.0 Safari/537.36","hardwareConcurrency":"8 cores","resolution":"1920x1080"},"proxy":{"mode":"socks5","host":"1.2.3.4","port":1080,"username":"u","password":"p","country":"DE"}},{"profile_name":"adspower two","os_type":"macOS","group_name":"Client work","description":"second"}]),
            ),
        );
        assert_eq!(s, 200, "{v}");
        valid_twin(tmp.path());
        for id in ids(tmp.path(), "dashboard") {
            let mut rec = read(tmp.path(), "dashboard", &id);
            numera_core::http::profile_fields::strip_server_owned(
                rec.as_object_mut().expect("record"),
            )
            .expect("strip owned");
            let errors = numera_core::http::profile_fields::check(&rec, "imported", &[])
                .expect("same HTTP schema");
            assert!(errors.is_empty(), "{errors:?}");
        }
    }
);
source_test!(
    c000_a_vendor_number_outside_the_contract_is_refused_with_its_bounds,
    "tests/test_write_contract_entry_points.py::test_a_vendor_number_outside_the_contract_is_refused_with_its_bounds",
    {
        vendor_refused(
            json!({"name":"ok","navigator":{"hardwareConcurrency":2000}}),
            "512",
            None,
        );
    }
);
source_test!(
    c000_an_imported_profile_can_still_be_edited_afterwards,
    "tests/test_write_contract_entry_points.py::test_an_imported_profile_can_still_be_edited_afterwards",
    {
        let tmp = common::TempDirectory::new("contract-import-edit").expect("root");
        let (s, v) = http(
            tmp.path(),
            "POST",
            "/api/profiles/import",
            importing(json!([{"name":"vendor"}])),
        );
        assert_eq!(s, 200, "{v}");
        let id = ids(tmp.path(), "dashboard").into_iter().next().expect("id");
        let (s, v) = put(tmp.path(), &json!(id), json!({"name":"renamed"}));
        assert_eq!(s, 200, "{v}");
    }
);
source_test!(
    c000_a_vendor_name_is_rendered_as_text_by_every_reader,
    "tests/test_write_contract_entry_points.py::test_a_vendor_name_is_rendered_as_text_by_every_reader",
    {
        let tmp = common::TempDirectory::new("contract-import-name").expect("root");
        http(
            tmp.path(),
            "POST",
            "/api/profiles/import",
            importing(json!([{"name":123}])),
        );
        made(tmp.path(), json!({"name":"innocent"}));
        let (s, rows) = http(tmp.path(), "GET", "/api/profiles", Value::Null);
        assert_eq!(s, 200);
        for p in rows.as_array().expect("rows") {
            assert!(p["name"].is_string());
        }
    }
);
source_test!(
    c000_the_native_branch_holds_the_same_line,
    "tests/test_write_contract_entry_points.py::test_the_native_branch_holds_the_same_line",
    {
        let tmp = common::TempDirectory::new("contract-native-name").expect("root");
        let (s, v) = http(
            tmp.path(),
            "POST",
            "/api/profiles/import",
            importing(native(
                json!([{"name":"one"},{"name":123},{"name":"three"}]),
            )),
        );
        assert_refused(s, &v, "name");
        assert!(v.to_string().contains("profiles[1]"));
        assert!(snapshot(tmp.path()).is_empty());
    }
);
source_test!(
    c000_the_importer_is_still_tolerant_about_the_name_a_vendor_uses,
    "tests/test_write_contract_entry_points.py::test_the_importer_is_still_tolerant_about_the_name_a_vendor_uses[name]",
    {
        vendor_alias(
            Value::Object(serde_json::Map::from_iter([(
                "profile_name".into(),
                json!("by profile_name"),
            )])),
            "name",
            json!("by profile_name"),
        );
    }
);
source_test!(
    c001_the_importer_is_still_tolerant_about_the_name_a_vendor_uses,
    "tests/test_write_contract_entry_points.py::test_the_importer_is_still_tolerant_about_the_name_a_vendor_uses[title]",
    {
        vendor_alias(
            Value::Object(serde_json::Map::from_iter([(
                "title".into(),
                json!("by title"),
            )])),
            "name",
            json!("by title"),
        );
    }
);
source_test!(
    c002_the_importer_is_still_tolerant_about_the_name_a_vendor_uses,
    "tests/test_write_contract_entry_points.py::test_the_importer_is_still_tolerant_about_the_name_a_vendor_uses[notes]",
    {
        vendor_alias(
            Value::Object(serde_json::Map::from_iter([
                ("name".into(), json!("n")),
                ("description".into(), json!("by description")),
            ])),
            "notes",
            json!("by description"),
        );
    }
);
source_test!(
    c003_the_importer_is_still_tolerant_about_the_name_a_vendor_uses,
    "tests/test_write_contract_entry_points.py::test_the_importer_is_still_tolerant_about_the_name_a_vendor_uses[nested user agent]",
    {
        vendor_alias(
            Value::Object(serde_json::Map::from_iter([
                ("name".into(), json!("n")),
                (
                    "fingerprint".into(),
                    Value::Object(serde_json::Map::from_iter([(
                        "ua".into(),
                        json!(
                            "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36"
                        ),
                    )])),
                ),
            ])),
            "browserVersion",
            json!("126.0.0.0"),
        );
    }
);
source_test!(
    c004_the_importer_is_still_tolerant_about_the_name_a_vendor_uses,
    "tests/test_write_contract_entry_points.py::test_the_importer_is_still_tolerant_about_the_name_a_vendor_uses[os_type]",
    {
        vendor_alias(
            Value::Object(serde_json::Map::from_iter([
                ("name".into(), json!("n")),
                ("os_type".into(), json!("macOS")),
            ])),
            "os",
            json!("macOS"),
        );
    }
);
source_test!(
    c005_the_importer_is_still_tolerant_about_the_name_a_vendor_uses,
    "tests/test_write_contract_entry_points.py::test_the_importer_is_still_tolerant_about_the_name_a_vendor_uses[screen_resolution]",
    {
        vendor_alias(
            Value::Object(serde_json::Map::from_iter([
                ("name".into(), json!("n")),
                ("screen_resolution".into(), json!("2560 x 1440")),
            ])),
            "screen",
            json!("2560x1440"),
        );
    }
);
source_test!(
    c006_the_importer_is_still_tolerant_about_the_name_a_vendor_uses,
    "tests/test_write_contract_entry_points.py::test_the_importer_is_still_tolerant_about_the_name_a_vendor_uses[nested locale]",
    {
        vendor_alias(
            Value::Object(serde_json::Map::from_iter([
                ("name".into(), json!("n")),
                (
                    "navigator".into(),
                    Value::Object(serde_json::Map::from_iter([(
                        "language".into(),
                        json!("de-DE"),
                    )])),
                ),
            ])),
            "locale",
            json!("de-DE"),
        );
    }
);
source_test!(
    c007_the_importer_is_still_tolerant_about_the_name_a_vendor_uses,
    "tests/test_write_contract_entry_points.py::test_the_importer_is_still_tolerant_about_the_name_a_vendor_uses[nested timezone]",
    {
        vendor_alias(
            Value::Object(serde_json::Map::from_iter([
                ("name".into(), json!("n")),
                (
                    "timezone".into(),
                    Value::Object(serde_json::Map::from_iter([(
                        "timezone".into(),
                        json!("Europe/Berlin"),
                    )])),
                ),
            ])),
            "timezone",
            json!("Europe/Berlin"),
        );
    }
);
source_test!(
    c008_the_importer_is_still_tolerant_about_the_name_a_vendor_uses,
    "tests/test_write_contract_entry_points.py::test_the_importer_is_still_tolerant_about_the_name_a_vendor_uses[hardware_concurrency]",
    {
        vendor_alias(
            Value::Object(serde_json::Map::from_iter([
                ("name".into(), json!("n")),
                ("hardware_concurrency".into(), json!(12)),
            ])),
            "cores",
            json!(12),
        );
    }
);
source_test!(
    c009_the_importer_is_still_tolerant_about_the_name_a_vendor_uses,
    "tests/test_write_contract_entry_points.py::test_the_importer_is_still_tolerant_about_the_name_a_vendor_uses[device_memory]",
    {
        vendor_alias(
            Value::Object(serde_json::Map::from_iter([
                ("name".into(), json!("n")),
                ("device_memory".into(), json!("16")),
            ])),
            "memory",
            json!(16),
        );
    }
);
source_test!(
    c010_the_importer_is_still_tolerant_about_the_name_a_vendor_uses,
    "tests/test_write_contract_entry_points.py::test_the_importer_is_still_tolerant_about_the_name_a_vendor_uses[unmaskedVendor]",
    {
        vendor_alias(
            Value::Object(serde_json::Map::from_iter([
                ("name".into(), json!("n")),
                ("unmaskedVendor".into(), json!("Google Inc. (NVIDIA)")),
            ])),
            "webglVendor",
            json!("Google Inc. (NVIDIA)"),
        );
    }
);
source_test!(
    c011_the_importer_is_still_tolerant_about_the_name_a_vendor_uses,
    "tests/test_write_contract_entry_points.py::test_the_importer_is_still_tolerant_about_the_name_a_vendor_uses[comma-separated tags]",
    {
        vendor_alias(
            Value::Object(serde_json::Map::from_iter([
                ("name".into(), json!("n")),
                ("tags".into(), json!("ads, client")),
            ])),
            "tags",
            Value::Array(vec![json!("ads"), json!("client")]),
        );
    }
);
source_test!(
    c012_the_importer_is_still_tolerant_about_the_name_a_vendor_uses,
    "tests/test_write_contract_entry_points.py::test_the_importer_is_still_tolerant_about_the_name_a_vendor_uses[group_name becomes a tag]",
    {
        vendor_alias(
            Value::Object(serde_json::Map::from_iter([
                ("name".into(), json!("n")),
                ("group_name".into(), json!("Client work")),
            ])),
            "tags",
            Value::Array(vec![json!("Client work")]),
        );
    }
);
source_test!(
    c000_a_missing_field_is_still_filled_in_coherently,
    "tests/test_write_contract_entry_points.py::test_a_missing_field_is_still_filled_in_coherently",
    {
        let tmp = common::TempDirectory::new("contract-sparse").expect("root");
        let (s, v) = http(
            tmp.path(),
            "POST",
            "/api/profiles/import",
            importing(json!([{"name":"sparse"}])),
        );
        assert_eq!(s, 200, "{v}");
        assert_eq!(
            v,
            json!({"imported":1,"format":"vendor","results":[{"name":"sparse","issues":[]}]})
        );
        let id = ids(tmp.path(), "dashboard").into_iter().next().expect("id");
        let rec = read(tmp.path(), "dashboard", &id);
        for f in ["userAgent", "locale", "timezone"] {
            assert!(!rec[f].as_str().expect("text").is_empty());
        }
        assert!(rec["tags"].is_array());
        assert!(rec["seed"].is_i64());
    }
);
source_test!(
    c000_a_proxy_a_vendor_actually_exports_still_arrives_whole,
    "tests/test_write_contract_entry_points.py::test_a_proxy_a_vendor_actually_exports_still_arrives_whole",
    {
        let tmp = common::TempDirectory::new("contract-import-proxy").expect("root");
        let (s, v) = http(
            tmp.path(),
            "POST",
            "/api/profiles/import",
            importing(
                json!([{"name":"with proxy","proxy":{"proxy_type":"socks4","ip":"203.0.113.9","proxy_port":"1080","login":"u","proxy_password":"p","geo":"NL"}}]),
            ),
        );
        assert_eq!(s, 200, "{v}");
        let rows = http(tmp.path(), "GET", "/api/profiles", Value::Null).1;
        let px = &rows[0]["proxy"];
        for (k, w) in [
            ("type", "SOCKS4"),
            ("host", "203.0.113.9"),
            ("port", "1080"),
            ("user", "u"),
            ("country", "NL"),
        ] {
            assert_eq!(px[k], w);
        }
    }
);
