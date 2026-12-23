use super::*;
source_test!(
    c000_context_deserialized_from_json_has_the_same_semantics,
    "tests/test_validation_context_regression.py::test_context_deserialized_from_json_has_the_same_semantics[engine record]",
    {
        let kind = serde_json::from_str::<String>("\"engine record\"").expect("decoded context");
        let value = if kind == write_contract::ENGINE_RECORD {
            record()
        } else {
            json!({"notes":"ok"})
        };
        assert!(problems(&value, Some(&kind)).is_empty());
        write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect("decoded context valid");
    }
);
source_test!(
    c001_context_deserialized_from_json_has_the_same_semantics,
    "tests/test_validation_context_regression.py::test_context_deserialized_from_json_has_the_same_semantics[dashboard patch]",
    {
        let kind = serde_json::from_str::<String>("\"dashboard patch\"").expect("decoded context");
        let value = if kind == write_contract::ENGINE_RECORD {
            record()
        } else {
            json!({"notes":"ok"})
        };
        assert!(problems(&value, Some(&kind)).is_empty());
        write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect("decoded context valid");
    }
);
source_test!(
    c000_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[False-None-engine record]",
    {
        let kind = "engine record".to_owned();
        let kind = if false {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = Value::Null;
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c001_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[False-None-dashboard patch]",
    {
        let kind = "dashboard patch".to_owned();
        let kind = if false {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = Value::Null;
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c002_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[False-None-engine object]",
    {
        let kind = "engine object".to_owned();
        let kind = if false {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = Value::Null;
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c003_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[False-17-engine record]",
    {
        let kind = "engine record".to_owned();
        let kind = if false {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = json!(17);
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c004_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[False-17-dashboard patch]",
    {
        let kind = "dashboard patch".to_owned();
        let kind = if false {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = json!(17);
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c005_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[False-17-engine object]",
    {
        let kind = "engine object".to_owned();
        let kind = if false {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = json!(17);
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c006_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[False-not a record-engine record]",
    {
        let kind = "engine record".to_owned();
        let kind = if false {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = json!("not a record");
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c007_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[False-not a record-dashboard patch]",
    {
        let kind = "dashboard patch".to_owned();
        let kind = if false {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = json!("not a record");
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c008_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[False-not a record-engine object]",
    {
        let kind = "engine object".to_owned();
        let kind = if false {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = json!("not a record");
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c009_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[False-value3-engine record]",
    {
        let kind = "engine record".to_owned();
        let kind = if false {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = Value::Array(vec![]);
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c010_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[False-value3-dashboard patch]",
    {
        let kind = "dashboard patch".to_owned();
        let kind = if false {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = Value::Array(vec![]);
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c011_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[False-value3-engine object]",
    {
        let kind = "engine object".to_owned();
        let kind = if false {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = Value::Array(vec![]);
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c012_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[False-value4-engine record]",
    {
        let kind = "engine record".to_owned();
        let kind = if false {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = Value::Array(vec![json!(1)]);
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c013_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[False-value4-dashboard patch]",
    {
        let kind = "dashboard patch".to_owned();
        let kind = if false {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = Value::Array(vec![json!(1)]);
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c014_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[False-value4-engine object]",
    {
        let kind = "engine object".to_owned();
        let kind = if false {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = Value::Array(vec![json!(1)]);
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c015_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[True-None-engine record]",
    {
        let kind = "engine record".to_owned();
        let kind = if true {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = Value::Null;
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c016_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[True-None-dashboard patch]",
    {
        let kind = "dashboard patch".to_owned();
        let kind = if true {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = Value::Null;
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c017_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[True-None-engine object]",
    {
        let kind = "engine object".to_owned();
        let kind = if true {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = Value::Null;
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c018_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[True-17-engine record]",
    {
        let kind = "engine record".to_owned();
        let kind = if true {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = json!(17);
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c019_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[True-17-dashboard patch]",
    {
        let kind = "dashboard patch".to_owned();
        let kind = if true {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = json!(17);
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c020_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[True-17-engine object]",
    {
        let kind = "engine object".to_owned();
        let kind = if true {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = json!(17);
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c021_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[True-not a record-engine record]",
    {
        let kind = "engine record".to_owned();
        let kind = if true {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = json!("not a record");
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c022_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[True-not a record-dashboard patch]",
    {
        let kind = "dashboard patch".to_owned();
        let kind = if true {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = json!("not a record");
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c023_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[True-not a record-engine object]",
    {
        let kind = "engine object".to_owned();
        let kind = if true {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = json!("not a record");
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c024_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[True-value3-engine record]",
    {
        let kind = "engine record".to_owned();
        let kind = if true {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = Value::Array(vec![]);
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c025_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[True-value3-dashboard patch]",
    {
        let kind = "dashboard patch".to_owned();
        let kind = if true {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = Value::Array(vec![]);
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c026_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[True-value3-engine object]",
    {
        let kind = "engine object".to_owned();
        let kind = if true {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = Value::Array(vec![]);
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c027_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[True-value4-engine record]",
    {
        let kind = "engine record".to_owned();
        let kind = if true {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = Value::Array(vec![json!(1)]);
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c028_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[True-value4-dashboard patch]",
    {
        let kind = "dashboard patch".to_owned();
        let kind = if true {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = Value::Array(vec![json!(1)]);
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);
source_test!(
    c029_wrong_declared_container_is_a_write_refusal,
    "tests/test_validation_context_regression.py::test_wrong_declared_container_is_a_write_refusal[True-value4-engine object]",
    {
        let kind = "engine object".to_owned();
        let kind = if true {
            serde_json::from_str::<String>(&serde_json::to_string(&kind).expect("encode"))
                .expect("decode")
        } else {
            kind
        };
        let value = Value::Array(vec![json!(1)]);
        let e = write_contract::require(Input::Json(&value), "profile", Some(&kind))
            .expect_err("wrong container");
        assert!(e.to_string().contains("profile"));
    }
);

#[path = "validation_context_regression/complete_context.rs"]
mod complete_context;
