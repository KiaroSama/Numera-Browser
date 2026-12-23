use super::*;
source_test!(
    c000_a_malformed_value_is_refused_on_create,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_create[tags-value0]",
    {
        refused_field(
            "create",
            "tags",
            Value::Array(vec![Value::Object(serde_json::Map::from_iter([]))]),
        );
    }
);
source_test!(
    c001_a_malformed_value_is_refused_on_create,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_create[tags-value1]",
    {
        refused_field("create", "tags", Value::Array(vec![json!("ok"), json!(17)]));
    }
);
source_test!(
    c002_a_malformed_value_is_refused_on_create,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_create[tags-work]",
    {
        refused_field("create", "tags", json!("work"));
    }
);
source_test!(
    c003_a_malformed_value_is_refused_on_create,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_create[ipBased-value3]",
    {
        refused_field(
            "create",
            "ipBased",
            Value::Array(vec![Value::Object(serde_json::Map::from_iter([(
                "a".into(),
                json!(1),
            )]))]),
        );
    }
);
source_test!(
    c004_a_malformed_value_is_refused_on_create,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_create[clearOnStart-value4]",
    {
        refused_field("create", "clearOnStart", Value::Array(vec![Value::Null]));
    }
);
source_test!(
    c005_a_malformed_value_is_refused_on_create,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_create[switchedOff-value5]",
    {
        refused_field(
            "create",
            "switchedOff",
            Value::Array(vec![Value::Array(vec![json!("nested")])]),
        );
    }
);
source_test!(
    c006_a_malformed_value_is_refused_on_create,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_create[fontList-17]",
    {
        refused_field("create", "fontList", json!(17));
    }
);
source_test!(
    c007_a_malformed_value_is_refused_on_create,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_create[fontList-value7]",
    {
        refused_field(
            "create",
            "fontList",
            Value::Object(serde_json::Map::from_iter([("Arial".into(), json!(true))])),
        );
    }
);
source_test!(
    c008_a_malformed_value_is_refused_on_create,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_create[cores-nan]",
    {
        refused_field("create", "cores", number("NaN"));
    }
);
source_test!(
    c009_a_malformed_value_is_refused_on_create,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_create[cores-inf]",
    {
        refused_field("create", "cores", number("Infinity"));
    }
);
source_test!(
    c010_a_malformed_value_is_refused_on_create,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_create[cores--4]",
    {
        refused_field("create", "cores", json!(-4));
    }
);
source_test!(
    c011_a_malformed_value_is_refused_on_create,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_create[memory--inf]",
    {
        refused_field("create", "memory", number("-Infinity"));
    }
);
source_test!(
    c012_a_malformed_value_is_refused_on_create,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_create[seed-nan]",
    {
        refused_field("create", "seed", number("NaN"));
    }
);
source_test!(
    c013_a_malformed_value_is_refused_on_create,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_create[mediaVideo-inf]",
    {
        refused_field("create", "mediaVideo", number("Infinity"));
    }
);
source_test!(
    c014_a_malformed_value_is_refused_on_create,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_create[devicePixelRatio-big]",
    {
        refused_field("create", "devicePixelRatio", json!("big"));
    }
);
source_test!(
    c015_a_malformed_value_is_refused_on_create,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_create[devicePixelRatio-0]",
    {
        refused_field("create", "devicePixelRatio", json!(0));
    }
);
source_test!(
    c016_a_malformed_value_is_refused_on_create,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_create[maxTouchPoints-value16]",
    {
        refused_field("create", "maxTouchPoints", Value::Array(vec![]));
    }
);
source_test!(
    c017_a_malformed_value_is_refused_on_create,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_create[canvas-5]",
    {
        refused_field("create", "canvas", json!(5));
    }
);
source_test!(
    c018_a_malformed_value_is_refused_on_create,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_create[webglRenderer-value18]",
    {
        refused_field(
            "create",
            "webglRenderer",
            Value::Object(serde_json::Map::from_iter([])),
        );
    }
);
source_test!(
    c019_a_malformed_value_is_refused_on_create,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_create[osVersion-value19]",
    {
        refused_field("create", "osVersion", Value::Array(vec![]));
    }
);
source_test!(
    c020_a_malformed_value_is_refused_on_create,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_create[deviceModel-12]",
    {
        refused_field("create", "deviceModel", json!(12));
    }
);
source_test!(
    c021_a_malformed_value_is_refused_on_create,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_create[browser-value21]",
    {
        refused_field("create", "browser", Value::Array(vec![json!("Chrome")]));
    }
);
source_test!(
    c022_a_malformed_value_is_refused_on_create,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_create[proxy-1.2.3.4:8080]",
    {
        refused_field("create", "proxy", json!("1.2.3.4:8080"));
    }
);
source_test!(
    c000_a_malformed_value_is_refused_on_update,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_update[tags-value0]",
    {
        refused_field(
            "update",
            "tags",
            Value::Array(vec![Value::Object(serde_json::Map::from_iter([]))]),
        );
    }
);
source_test!(
    c001_a_malformed_value_is_refused_on_update,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_update[tags-value1]",
    {
        refused_field("update", "tags", Value::Array(vec![json!("ok"), json!(17)]));
    }
);
source_test!(
    c002_a_malformed_value_is_refused_on_update,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_update[tags-work]",
    {
        refused_field("update", "tags", json!("work"));
    }
);
source_test!(
    c003_a_malformed_value_is_refused_on_update,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_update[ipBased-value3]",
    {
        refused_field(
            "update",
            "ipBased",
            Value::Array(vec![Value::Object(serde_json::Map::from_iter([(
                "a".into(),
                json!(1),
            )]))]),
        );
    }
);
source_test!(
    c004_a_malformed_value_is_refused_on_update,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_update[clearOnStart-value4]",
    {
        refused_field("update", "clearOnStart", Value::Array(vec![Value::Null]));
    }
);
source_test!(
    c005_a_malformed_value_is_refused_on_update,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_update[switchedOff-value5]",
    {
        refused_field(
            "update",
            "switchedOff",
            Value::Array(vec![Value::Array(vec![json!("nested")])]),
        );
    }
);
source_test!(
    c006_a_malformed_value_is_refused_on_update,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_update[fontList-17]",
    {
        refused_field("update", "fontList", json!(17));
    }
);
source_test!(
    c007_a_malformed_value_is_refused_on_update,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_update[fontList-value7]",
    {
        refused_field(
            "update",
            "fontList",
            Value::Object(serde_json::Map::from_iter([("Arial".into(), json!(true))])),
        );
    }
);
source_test!(
    c008_a_malformed_value_is_refused_on_update,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_update[cores-nan]",
    {
        refused_field("update", "cores", number("NaN"));
    }
);
source_test!(
    c009_a_malformed_value_is_refused_on_update,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_update[cores-inf]",
    {
        refused_field("update", "cores", number("Infinity"));
    }
);
source_test!(
    c010_a_malformed_value_is_refused_on_update,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_update[cores--4]",
    {
        refused_field("update", "cores", json!(-4));
    }
);
source_test!(
    c011_a_malformed_value_is_refused_on_update,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_update[memory--inf]",
    {
        refused_field("update", "memory", number("-Infinity"));
    }
);
source_test!(
    c012_a_malformed_value_is_refused_on_update,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_update[seed-nan]",
    {
        refused_field("update", "seed", number("NaN"));
    }
);
source_test!(
    c013_a_malformed_value_is_refused_on_update,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_update[mediaVideo-inf]",
    {
        refused_field("update", "mediaVideo", number("Infinity"));
    }
);
source_test!(
    c014_a_malformed_value_is_refused_on_update,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_update[devicePixelRatio-big]",
    {
        refused_field("update", "devicePixelRatio", json!("big"));
    }
);
source_test!(
    c015_a_malformed_value_is_refused_on_update,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_update[devicePixelRatio-0]",
    {
        refused_field("update", "devicePixelRatio", json!(0));
    }
);
source_test!(
    c016_a_malformed_value_is_refused_on_update,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_update[maxTouchPoints-value16]",
    {
        refused_field("update", "maxTouchPoints", Value::Array(vec![]));
    }
);
source_test!(
    c017_a_malformed_value_is_refused_on_update,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_update[canvas-5]",
    {
        refused_field("update", "canvas", json!(5));
    }
);
source_test!(
    c018_a_malformed_value_is_refused_on_update,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_update[webglRenderer-value18]",
    {
        refused_field(
            "update",
            "webglRenderer",
            Value::Object(serde_json::Map::from_iter([])),
        );
    }
);
source_test!(
    c019_a_malformed_value_is_refused_on_update,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_update[osVersion-value19]",
    {
        refused_field("update", "osVersion", Value::Array(vec![]));
    }
);
source_test!(
    c020_a_malformed_value_is_refused_on_update,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_update[deviceModel-12]",
    {
        refused_field("update", "deviceModel", json!(12));
    }
);
source_test!(
    c021_a_malformed_value_is_refused_on_update,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_update[browser-value21]",
    {
        refused_field("update", "browser", Value::Array(vec![json!("Chrome")]));
    }
);
source_test!(
    c022_a_malformed_value_is_refused_on_update,
    "tests/test_profile_schema.py::test_a_malformed_value_is_refused_on_update[proxy-1.2.3.4:8080]",
    {
        refused_field("update", "proxy", json!("1.2.3.4:8080"));
    }
);
source_test!(
    c000_a_malformed_entry_refuses_the_whole_batch,
    "tests/test_profile_schema.py::test_a_malformed_entry_refuses_the_whole_batch[tags-value0]",
    {
        refused_field(
            "batch",
            "tags",
            Value::Array(vec![Value::Object(serde_json::Map::from_iter([]))]),
        );
    }
);
source_test!(
    c001_a_malformed_entry_refuses_the_whole_batch,
    "tests/test_profile_schema.py::test_a_malformed_entry_refuses_the_whole_batch[tags-value1]",
    {
        refused_field("batch", "tags", Value::Array(vec![json!("ok"), json!(17)]));
    }
);
source_test!(
    c002_a_malformed_entry_refuses_the_whole_batch,
    "tests/test_profile_schema.py::test_a_malformed_entry_refuses_the_whole_batch[tags-work]",
    {
        refused_field("batch", "tags", json!("work"));
    }
);
source_test!(
    c003_a_malformed_entry_refuses_the_whole_batch,
    "tests/test_profile_schema.py::test_a_malformed_entry_refuses_the_whole_batch[ipBased-value3]",
    {
        refused_field(
            "batch",
            "ipBased",
            Value::Array(vec![Value::Object(serde_json::Map::from_iter([(
                "a".into(),
                json!(1),
            )]))]),
        );
    }
);
source_test!(
    c004_a_malformed_entry_refuses_the_whole_batch,
    "tests/test_profile_schema.py::test_a_malformed_entry_refuses_the_whole_batch[clearOnStart-value4]",
    {
        refused_field("batch", "clearOnStart", Value::Array(vec![Value::Null]));
    }
);
source_test!(
    c005_a_malformed_entry_refuses_the_whole_batch,
    "tests/test_profile_schema.py::test_a_malformed_entry_refuses_the_whole_batch[switchedOff-value5]",
    {
        refused_field(
            "batch",
            "switchedOff",
            Value::Array(vec![Value::Array(vec![json!("nested")])]),
        );
    }
);
source_test!(
    c006_a_malformed_entry_refuses_the_whole_batch,
    "tests/test_profile_schema.py::test_a_malformed_entry_refuses_the_whole_batch[fontList-17]",
    {
        refused_field("batch", "fontList", json!(17));
    }
);
source_test!(
    c007_a_malformed_entry_refuses_the_whole_batch,
    "tests/test_profile_schema.py::test_a_malformed_entry_refuses_the_whole_batch[fontList-value7]",
    {
        refused_field(
            "batch",
            "fontList",
            Value::Object(serde_json::Map::from_iter([("Arial".into(), json!(true))])),
        );
    }
);
source_test!(
    c008_a_malformed_entry_refuses_the_whole_batch,
    "tests/test_profile_schema.py::test_a_malformed_entry_refuses_the_whole_batch[cores-nan]",
    {
        refused_field("batch", "cores", number("NaN"));
    }
);
source_test!(
    c009_a_malformed_entry_refuses_the_whole_batch,
    "tests/test_profile_schema.py::test_a_malformed_entry_refuses_the_whole_batch[cores-inf]",
    {
        refused_field("batch", "cores", number("Infinity"));
    }
);
source_test!(
    c010_a_malformed_entry_refuses_the_whole_batch,
    "tests/test_profile_schema.py::test_a_malformed_entry_refuses_the_whole_batch[cores--4]",
    {
        refused_field("batch", "cores", json!(-4));
    }
);
source_test!(
    c011_a_malformed_entry_refuses_the_whole_batch,
    "tests/test_profile_schema.py::test_a_malformed_entry_refuses_the_whole_batch[memory--inf]",
    {
        refused_field("batch", "memory", number("-Infinity"));
    }
);
source_test!(
    c012_a_malformed_entry_refuses_the_whole_batch,
    "tests/test_profile_schema.py::test_a_malformed_entry_refuses_the_whole_batch[seed-nan]",
    {
        refused_field("batch", "seed", number("NaN"));
    }
);
source_test!(
    c013_a_malformed_entry_refuses_the_whole_batch,
    "tests/test_profile_schema.py::test_a_malformed_entry_refuses_the_whole_batch[mediaVideo-inf]",
    {
        refused_field("batch", "mediaVideo", number("Infinity"));
    }
);
source_test!(
    c014_a_malformed_entry_refuses_the_whole_batch,
    "tests/test_profile_schema.py::test_a_malformed_entry_refuses_the_whole_batch[devicePixelRatio-big]",
    {
        refused_field("batch", "devicePixelRatio", json!("big"));
    }
);
source_test!(
    c015_a_malformed_entry_refuses_the_whole_batch,
    "tests/test_profile_schema.py::test_a_malformed_entry_refuses_the_whole_batch[devicePixelRatio-0]",
    {
        refused_field("batch", "devicePixelRatio", json!(0));
    }
);
source_test!(
    c016_a_malformed_entry_refuses_the_whole_batch,
    "tests/test_profile_schema.py::test_a_malformed_entry_refuses_the_whole_batch[maxTouchPoints-value16]",
    {
        refused_field("batch", "maxTouchPoints", Value::Array(vec![]));
    }
);
source_test!(
    c017_a_malformed_entry_refuses_the_whole_batch,
    "tests/test_profile_schema.py::test_a_malformed_entry_refuses_the_whole_batch[canvas-5]",
    {
        refused_field("batch", "canvas", json!(5));
    }
);
source_test!(
    c018_a_malformed_entry_refuses_the_whole_batch,
    "tests/test_profile_schema.py::test_a_malformed_entry_refuses_the_whole_batch[webglRenderer-value18]",
    {
        refused_field(
            "batch",
            "webglRenderer",
            Value::Object(serde_json::Map::from_iter([])),
        );
    }
);
source_test!(
    c019_a_malformed_entry_refuses_the_whole_batch,
    "tests/test_profile_schema.py::test_a_malformed_entry_refuses_the_whole_batch[osVersion-value19]",
    {
        refused_field("batch", "osVersion", Value::Array(vec![]));
    }
);
source_test!(
    c020_a_malformed_entry_refuses_the_whole_batch,
    "tests/test_profile_schema.py::test_a_malformed_entry_refuses_the_whole_batch[deviceModel-12]",
    {
        refused_field("batch", "deviceModel", json!(12));
    }
);
source_test!(
    c021_a_malformed_entry_refuses_the_whole_batch,
    "tests/test_profile_schema.py::test_a_malformed_entry_refuses_the_whole_batch[browser-value21]",
    {
        refused_field("batch", "browser", Value::Array(vec![json!("Chrome")]));
    }
);
source_test!(
    c022_a_malformed_entry_refuses_the_whole_batch,
    "tests/test_profile_schema.py::test_a_malformed_entry_refuses_the_whole_batch[proxy-1.2.3.4:8080]",
    {
        refused_field("batch", "proxy", json!("1.2.3.4:8080"));
    }
);

#[path = "profile_schema/bulk_and_roundtrip.rs"]
mod bulk_and_roundtrip;
