use super::*;
source_test!(
    c000_an_integer_too_large_for_a_float_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_integer_too_large_for_a_float_is_refused_by_field[cores]",
    {
        refused_field("create","cores",serde_json::from_str::<Value>("10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000").expect("large integer"));
    }
);
source_test!(
    c001_an_integer_too_large_for_a_float_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_integer_too_large_for_a_float_is_refused_by_field[cores-neg]",
    {
        refused_field("create","cores",serde_json::from_str::<Value>("-10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000").expect("large integer"));
    }
);
source_test!(
    c002_an_integer_too_large_for_a_float_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_integer_too_large_for_a_float_is_refused_by_field[memory]",
    {
        refused_field("create","memory",serde_json::from_str::<Value>("10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000").expect("large integer"));
    }
);
source_test!(
    c003_an_integer_too_large_for_a_float_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_integer_too_large_for_a_float_is_refused_by_field[memory-neg]",
    {
        refused_field("create","memory",serde_json::from_str::<Value>("-10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000").expect("large integer"));
    }
);
source_test!(
    c004_an_integer_too_large_for_a_float_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_integer_too_large_for_a_float_is_refused_by_field[mediaVideo]",
    {
        refused_field("create","mediaVideo",serde_json::from_str::<Value>("10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000").expect("large integer"));
    }
);
source_test!(
    c005_an_integer_too_large_for_a_float_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_integer_too_large_for_a_float_is_refused_by_field[mediaVideo-neg]",
    {
        refused_field("create","mediaVideo",serde_json::from_str::<Value>("-10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000").expect("large integer"));
    }
);
source_test!(
    c006_an_integer_too_large_for_a_float_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_integer_too_large_for_a_float_is_refused_by_field[mediaAudio]",
    {
        refused_field("create","mediaAudio",serde_json::from_str::<Value>("10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000").expect("large integer"));
    }
);
source_test!(
    c007_an_integer_too_large_for_a_float_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_integer_too_large_for_a_float_is_refused_by_field[mediaAudio-neg]",
    {
        refused_field("create","mediaAudio",serde_json::from_str::<Value>("-10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000").expect("large integer"));
    }
);
source_test!(
    c008_an_integer_too_large_for_a_float_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_integer_too_large_for_a_float_is_refused_by_field[mediaSpeakers]",
    {
        refused_field("create","mediaSpeakers",serde_json::from_str::<Value>("10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000").expect("large integer"));
    }
);
source_test!(
    c009_an_integer_too_large_for_a_float_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_integer_too_large_for_a_float_is_refused_by_field[mediaSpeakers-neg]",
    {
        refused_field("create","mediaSpeakers",serde_json::from_str::<Value>("-10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000").expect("large integer"));
    }
);
source_test!(
    c010_an_integer_too_large_for_a_float_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_integer_too_large_for_a_float_is_refused_by_field[maxTouchPoints]",
    {
        refused_field("create","maxTouchPoints",serde_json::from_str::<Value>("10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000").expect("large integer"));
    }
);
source_test!(
    c011_an_integer_too_large_for_a_float_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_integer_too_large_for_a_float_is_refused_by_field[maxTouchPoints-neg]",
    {
        refused_field("create","maxTouchPoints",serde_json::from_str::<Value>("-10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000").expect("large integer"));
    }
);
source_test!(
    c012_an_integer_too_large_for_a_float_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_integer_too_large_for_a_float_is_refused_by_field[devicePixelRatio]",
    {
        refused_field("create","devicePixelRatio",serde_json::from_str::<Value>("10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000").expect("large integer"));
    }
);
source_test!(
    c013_an_integer_too_large_for_a_float_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_integer_too_large_for_a_float_is_refused_by_field[devicePixelRatio-neg]",
    {
        refused_field("create","devicePixelRatio",serde_json::from_str::<Value>("-10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000").expect("large integer"));
    }
);
source_test!(
    c014_an_integer_too_large_for_a_float_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_integer_too_large_for_a_float_is_refused_by_field[seed]",
    {
        refused_field("create","seed",serde_json::from_str::<Value>("10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000").expect("large integer"));
    }
);
source_test!(
    c015_an_integer_too_large_for_a_float_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_integer_too_large_for_a_float_is_refused_by_field[seed-neg]",
    {
        refused_field("create","seed",serde_json::from_str::<Value>("-10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000").expect("large integer"));
    }
);
source_test!(
    c000_the_refusal_does_not_echo_the_whole_number_back,
    "tests/test_write_contract_entry_points.py::test_the_refusal_does_not_echo_the_whole_number_back",
    {
        let tmp = common::TempDirectory::new("contract-huge-message").expect("root");
        let mut payload = json!({"name":"huge"});
        payload["cores"] = big(4000, false);
        let (s, v) = http(tmp.path(), "POST", "/api/profiles", payload);
        assert_refused(s, &v, "cores");
        assert!(v.to_string().len() < 500);
    }
);
source_test!(
    c000_an_integer_past_the_decoder_limit_is_a_bad_request_not_a_crash,
    "tests/test_write_contract_entry_points.py::test_an_integer_past_the_decoder_limit_is_a_bad_request_not_a_crash",
    {
        let tmp = common::TempDirectory::new("contract-decoder-limit").expect("root");
        let body = format!(r#"{{"name":"huge","cores":1{}}}"#, "0".repeat(5000));
        let (s, v) = http_raw(tmp.path(), "POST", "/api/profiles", body.into_bytes());
        assert!((400..500).contains(&s), "{v}");
        assert!(ids(tmp.path(), "dashboard").is_empty());
    }
);
source_test!(
    c000_a_huge_integer_is_refused_on_every_write_route,
    "tests/test_write_contract_entry_points.py::test_a_huge_integer_is_refused_on_every_write_route[/api/profiles/batch-body0]",
    {
        let tmp = common::TempDirectory::new("contract-huge").expect("root");
        let(s,v)=http(tmp.path(),"POST","/api/profiles/batch",Value::Object(serde_json::Map::from_iter([("profiles".into(),Value::Array(vec![Value::Object(serde_json::Map::from_iter([("name".into(),json!("a"))])),Value::Object(serde_json::Map::from_iter([("name".into(),json!("b")),("cores".into(),serde_json::from_str::<Value>("10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000").expect("large integer"))]))]))])));
        assert_refused(s, &v, "cores");
        assert!(ids(tmp.path(), "dashboard").is_empty());
        assert!(ids(tmp.path(), "profiles").is_empty());
    }
);
source_test!(
    c001_a_huge_integer_is_refused_on_every_write_route,
    "tests/test_write_contract_entry_points.py::test_a_huge_integer_is_refused_on_every_write_route[/api/profiles/bulk-body1]",
    {
        let tmp = common::TempDirectory::new("contract-huge").expect("root");
        let(s,v)=http(tmp.path(),"POST","/api/profiles/bulk",Value::Object(serde_json::Map::from_iter([("ids".into(),Value::Array(vec![])),("patch".into(),Value::Object(serde_json::Map::from_iter([("cores".into(),serde_json::from_str::<Value>("10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000").expect("large integer"))])))])));
        assert_refused(s, &v, "cores");
        assert!(ids(tmp.path(), "dashboard").is_empty());
        assert!(ids(tmp.path(), "profiles").is_empty());
    }
);
source_test!(
    c000_a_huge_integer_in_a_native_import_is_refused_too,
    "tests/test_write_contract_entry_points.py::test_a_huge_integer_in_a_native_import_is_refused_too",
    {
        let tmp = common::TempDirectory::new("contract-native-huge").expect("root");
        let mut p = json!({"name":"huge"});
        p["seed"] = big(400, false);
        let (s, v) = http(
            tmp.path(),
            "POST",
            "/api/profiles/import",
            importing(native(Value::Array(vec![p]))),
        );
        assert_refused(s, &v, "seed");
        assert!(ids(tmp.path(), "dashboard").is_empty());
    }
);
source_test!(
    c000_an_integer_inside_the_range_is_still_accepted,
    "tests/test_write_contract_entry_points.py::test_an_integer_inside_the_range_is_still_accepted",
    {
        let tmp = common::TempDirectory::new("contract-in-range").expect("root");
        let p = made(
            tmp.path(),
            json!({"name":"fine","cores":16,"memory":32,"seed":4503599627370496i64,"maxTouchPoints":0}),
        );
        assert_eq!(
            read(tmp.path(), "dashboard", p["id"].as_str().expect("id"))["seed"],
            4503599627370496i64
        );
    }
);
source_test!(
    c000_a_non_string_tag_operand_is_refused_not_raised,
    "tests/test_write_contract_entry_points.py::test_a_non_string_tag_operand_is_refused_not_raised[[{}]-addTags]",
    {
        refused_field(
            "bulk",
            "addTags",
            Value::Array(vec![Value::Object(serde_json::Map::from_iter([]))]),
        );
    }
);
source_test!(
    c001_a_non_string_tag_operand_is_refused_not_raised,
    "tests/test_write_contract_entry_points.py::test_a_non_string_tag_operand_is_refused_not_raised[[{}]-removeTags]",
    {
        refused_field(
            "bulk",
            "removeTags",
            Value::Array(vec![Value::Object(serde_json::Map::from_iter([]))]),
        );
    }
);
source_test!(
    c002_a_non_string_tag_operand_is_refused_not_raised,
    "tests/test_write_contract_entry_points.py::test_a_non_string_tag_operand_is_refused_not_raised[[{'name': 'work'}]-addTags]",
    {
        refused_field(
            "bulk",
            "addTags",
            Value::Array(vec![Value::Object(serde_json::Map::from_iter([(
                "name".into(),
                json!("work"),
            )]))]),
        );
    }
);
source_test!(
    c003_a_non_string_tag_operand_is_refused_not_raised,
    "tests/test_write_contract_entry_points.py::test_a_non_string_tag_operand_is_refused_not_raised[[{'name': 'work'}]-removeTags]",
    {
        refused_field(
            "bulk",
            "removeTags",
            Value::Array(vec![Value::Object(serde_json::Map::from_iter([(
                "name".into(),
                json!("work"),
            )]))]),
        );
    }
);
source_test!(
    c004_a_non_string_tag_operand_is_refused_not_raised,
    "tests/test_write_contract_entry_points.py::test_a_non_string_tag_operand_is_refused_not_raised[['ok', 17]-addTags]",
    {
        refused_field(
            "bulk",
            "addTags",
            Value::Array(vec![json!("ok"), json!(17)]),
        );
    }
);
source_test!(
    c005_a_non_string_tag_operand_is_refused_not_raised,
    "tests/test_write_contract_entry_points.py::test_a_non_string_tag_operand_is_refused_not_raised[['ok', 17]-removeTags]",
    {
        refused_field(
            "bulk",
            "removeTags",
            Value::Array(vec![json!("ok"), json!(17)]),
        );
    }
);
source_test!(
    c006_a_non_string_tag_operand_is_refused_not_raised,
    "tests/test_write_contract_entry_points.py::test_a_non_string_tag_operand_is_refused_not_raised[[None]-addTags]",
    {
        refused_field("bulk", "addTags", Value::Array(vec![Value::Null]));
    }
);
source_test!(
    c007_a_non_string_tag_operand_is_refused_not_raised,
    "tests/test_write_contract_entry_points.py::test_a_non_string_tag_operand_is_refused_not_raised[[None]-removeTags]",
    {
        refused_field("bulk", "removeTags", Value::Array(vec![Value::Null]));
    }
);
source_test!(
    c008_a_non_string_tag_operand_is_refused_not_raised,
    "tests/test_write_contract_entry_points.py::test_a_non_string_tag_operand_is_refused_not_raised[[['nested']]-addTags]",
    {
        refused_field(
            "bulk",
            "addTags",
            Value::Array(vec![Value::Array(vec![json!("nested")])]),
        );
    }
);
source_test!(
    c009_a_non_string_tag_operand_is_refused_not_raised,
    "tests/test_write_contract_entry_points.py::test_a_non_string_tag_operand_is_refused_not_raised[[['nested']]-removeTags]",
    {
        refused_field(
            "bulk",
            "removeTags",
            Value::Array(vec![Value::Array(vec![json!("nested")])]),
        );
    }
);
source_test!(
    c010_a_non_string_tag_operand_is_refused_not_raised,
    "tests/test_write_contract_entry_points.py::test_a_non_string_tag_operand_is_refused_not_raised[['ok', None]-addTags]",
    {
        refused_field(
            "bulk",
            "addTags",
            Value::Array(vec![json!("ok"), Value::Null]),
        );
    }
);
source_test!(
    c011_a_non_string_tag_operand_is_refused_not_raised,
    "tests/test_write_contract_entry_points.py::test_a_non_string_tag_operand_is_refused_not_raised[['ok', None]-removeTags]",
    {
        refused_field(
            "bulk",
            "removeTags",
            Value::Array(vec![json!("ok"), Value::Null]),
        );
    }
);
source_test!(
    c000_a_tag_operand_that_is_not_a_list_is_still_refused,
    "tests/test_write_contract_entry_points.py::test_a_tag_operand_that_is_not_a_list_is_still_refused",
    {
        refused_field("bulk", "addTags", json!("work"));
    }
);
source_test!(
    c000_string_tag_operands_still_add_and_remove,
    "tests/test_write_contract_entry_points.py::test_string_tag_operands_still_add_and_remove",
    {
        tag_operands(
            json!({"addTags":["new"],"removeTags":["old"]}),
            json!(["new"]),
        );
    }
);
source_test!(
    c000_an_empty_tag_operand_is_not_an_error,
    "tests/test_write_contract_entry_points.py::test_an_empty_tag_operand_is_not_an_error",
    {
        tag_operands(json!({"addTags":[]}), json!(["old"]));
    }
);
source_test!(
    c000_an_unrenderable_vendor_value_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_unrenderable_vendor_value_is_refused_by_field[numeric name]",
    {
        vendor_refused(
            Value::Object(serde_json::Map::from_iter([("name".into(), json!(123))])),
            "name",
            None,
        );
    }
);
source_test!(
    c001_an_unrenderable_vendor_value_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_unrenderable_vendor_value_is_refused_by_field[list name]",
    {
        vendor_refused(
            Value::Object(serde_json::Map::from_iter([(
                "name".into(),
                Value::Array(vec![json!("a")]),
            )])),
            "name",
            None,
        );
    }
);
source_test!(
    c002_an_unrenderable_vendor_value_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_unrenderable_vendor_value_is_refused_by_field[numeric notes]",
    {
        vendor_refused(
            Value::Object(serde_json::Map::from_iter([
                ("name".into(), json!("ok")),
                ("notes".into(), json!(5)),
            ])),
            "notes",
            None,
        );
    }
);
source_test!(
    c003_an_unrenderable_vendor_value_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_unrenderable_vendor_value_is_refused_by_field[object timezone]",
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
            None,
        );
    }
);
source_test!(
    c004_an_unrenderable_vendor_value_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_unrenderable_vendor_value_is_refused_by_field[numeric webgl vendor]",
    {
        vendor_refused(
            Value::Object(serde_json::Map::from_iter([
                ("name".into(), json!("ok")),
                ("webgl_vendor".into(), json!(7)),
            ])),
            "webglVendor",
            None,
        );
    }
);
source_test!(
    c005_an_unrenderable_vendor_value_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_unrenderable_vendor_value_is_refused_by_field[object in the tag list]",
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
            None,
        );
    }
);
source_test!(
    c006_an_unrenderable_vendor_value_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_unrenderable_vendor_value_is_refused_by_field[number in the tag list]",
    {
        vendor_refused(
            Value::Object(serde_json::Map::from_iter([
                ("name".into(), json!("ok")),
                ("tags".into(), Value::Array(vec![json!("fine"), json!(17)])),
            ])),
            "tags",
            None,
        );
    }
);
source_test!(
    c007_an_unrenderable_vendor_value_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_unrenderable_vendor_value_is_refused_by_field[object proxy user]",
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
            None,
        );
    }
);
source_test!(
    c008_an_unrenderable_vendor_value_is_refused_by_field,
    "tests/test_write_contract_entry_points.py::test_an_unrenderable_vendor_value_is_refused_by_field[list proxy country]",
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
            None,
        );
    }
);

#[path = "write_contract_entry_points/import_and_vendor.rs"]
mod import_and_vendor;
