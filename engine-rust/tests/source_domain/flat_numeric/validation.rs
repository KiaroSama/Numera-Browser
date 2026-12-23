use crate::*;

pub(super) fn every_flat_number_has_exactly_one_model_rule() {
    let p = policy();
    let table = p["tables"]["Fingerprint"]
        .as_object()
        .expect("fingerprint policy");
    let mut by_dash = BTreeMap::<String, Vec<&Value>>::new();
    for rule in table.values() {
        if let Some(dash) = rule["dash"].as_str().filter(|s| !s.is_empty()) {
            by_dash.entry(dash.into()).or_default().push(rule);
        }
    }
    assert_eq!(
        by_dash.keys().cloned().collect::<BTreeSet<_>>(),
        p["ranges"]
            .as_object()
            .expect("number ranges")
            .keys()
            .cloned()
            .collect()
    );
    for (dash, rules) in by_dash {
        assert_eq!(rules.len(), 1, "{dash}");
        assert_eq!(rules[0]["bounds"], p["ranges"][&dash]);
        let low = p["ranges"][&dash][0].clone();
        let mut input = json!({"name":"n"});
        input[&dash] = low;
        assert!(
            validation::flat_number_problems(&input)
                .expect("flat validator")
                .is_empty()
        );
        input[&dash] = json!(true);
        assert!(
            validation::flat_number_problems(&input)
                .expect("flat validator")
                .iter()
                .any(|p| p.contains(&format!("'{dash}'")))
        );
    }
}

pub(super) fn a_fractional_count_is_refused_before_conversion_case_001() {
    let input = json!({"name":"n", "cores":1.5});
    let found = problems(&input);
    assert!(!found.is_empty());
    assert!(
        found[0].contains("whole number") && found[0].contains("'cores'"),
        "{found:?}"
    );
}

pub(super) fn a_fractional_count_is_refused_before_conversion_case_002() {
    let input = json!({"name":"n", "mediaVideo":1.5});
    let found = problems(&input);
    assert!(!found.is_empty());
    assert!(
        found[0].contains("whole number") && found[0].contains("'mediaVideo'"),
        "{found:?}"
    );
}

pub(super) fn a_fractional_count_is_refused_before_conversion_case_003() {
    let input = json!({"name":"n", "mediaAudio":1.5});
    let found = problems(&input);
    assert!(!found.is_empty());
    assert!(
        found[0].contains("whole number") && found[0].contains("'mediaAudio'"),
        "{found:?}"
    );
}

pub(super) fn a_fractional_count_is_refused_before_conversion_case_004() {
    let input = json!({"name":"n", "mediaSpeakers":1.5});
    let found = problems(&input);
    assert!(!found.is_empty());
    assert!(
        found[0].contains("whole number") && found[0].contains("'mediaSpeakers'"),
        "{found:?}"
    );
}

pub(super) fn a_fractional_count_is_refused_before_conversion_case_005() {
    let input = json!({"name":"n", "maxTouchPoints":1.5});
    let found = problems(&input);
    assert!(!found.is_empty());
    assert!(
        found[0].contains("whole number") && found[0].contains("'maxTouchPoints'"),
        "{found:?}"
    );
}

pub(super) fn a_fractional_count_is_refused_before_conversion_case_006() {
    let input = json!({"name":"n", "seed":1.5});
    let found = problems(&input);
    assert!(!found.is_empty());
    assert!(
        found[0].contains("whole number") && found[0].contains("'seed'"),
        "{found:?}"
    );
}

pub(super) fn a_fractional_count_is_refused_before_conversion_case_007() {
    let input = json!({"name":"n", "cores":2.25});
    let found = problems(&input);
    assert!(!found.is_empty());
    assert!(
        found[0].contains("whole number") && found[0].contains("'cores'"),
        "{found:?}"
    );
}

pub(super) fn a_fractional_count_is_refused_before_conversion_case_008() {
    let input = json!({"name":"n", "mediaVideo":2.25});
    let found = problems(&input);
    assert!(!found.is_empty());
    assert!(
        found[0].contains("whole number") && found[0].contains("'mediaVideo'"),
        "{found:?}"
    );
}

pub(super) fn a_fractional_count_is_refused_before_conversion_case_009() {
    let input = json!({"name":"n", "mediaAudio":2.25});
    let found = problems(&input);
    assert!(!found.is_empty());
    assert!(
        found[0].contains("whole number") && found[0].contains("'mediaAudio'"),
        "{found:?}"
    );
}

pub(super) fn a_fractional_count_is_refused_before_conversion_case_010() {
    let input = json!({"name":"n", "mediaSpeakers":2.25});
    let found = problems(&input);
    assert!(!found.is_empty());
    assert!(
        found[0].contains("whole number") && found[0].contains("'mediaSpeakers'"),
        "{found:?}"
    );
}

pub(super) fn a_fractional_count_is_refused_before_conversion_case_011() {
    let input = json!({"name":"n", "maxTouchPoints":2.25});
    let found = problems(&input);
    assert!(!found.is_empty());
    assert!(
        found[0].contains("whole number") && found[0].contains("'maxTouchPoints'"),
        "{found:?}"
    );
}

pub(super) fn a_fractional_count_is_refused_before_conversion_case_012() {
    let input = json!({"name":"n", "seed":2.25});
    let found = problems(&input);
    assert!(!found.is_empty());
    assert!(
        found[0].contains("whole number") && found[0].contains("'seed'"),
        "{found:?}"
    );
}

pub(super) fn memory_refuses_a_fraction_no_device_reports() {
    assert!(!problems(&json!({"name":"n","memory":3.5})).is_empty());
}

pub(super) fn legal_values_still_pass_and_survive_conversion_case_014() {
    let sent = json!(8);
    let input = json!({"name":"n","os":"windows", "cores":sent});
    assert!(problems(&input).is_empty());
    let fp = convert(input);
    assert_number_eq(&native_number(&fp, "cores"), &sent);
}

pub(super) fn legal_values_still_pass_and_survive_conversion_case_015() {
    let sent = json!(2.0);
    let input = json!({"name":"n","os":"windows", "cores":sent});
    assert!(problems(&input).is_empty());
    let fp = convert(input);
    assert_number_eq(&native_number(&fp, "cores"), &sent);
}

pub(super) fn legal_values_still_pass_and_survive_conversion_case_016() {
    let sent = json!(7);
    let input = json!({"name":"n","os":"windows", "seed":sent});
    assert!(problems(&input).is_empty());
    let fp = convert(input);
    assert_number_eq(&native_number(&fp, "seed"), &sent);
}

pub(super) fn legal_values_still_pass_and_survive_conversion_case_017() {
    let sent = json!(9007199254740992_u64);
    let input = json!({"name":"n","os":"windows", "seed":sent});
    assert!(problems(&input).is_empty());
    let fp = convert(input);
    assert_number_eq(&native_number(&fp, "seed"), &sent);
}

pub(super) fn legal_values_still_pass_and_survive_conversion_case_018() {
    let sent = json!(0.25);
    let input = json!({"name":"n","os":"windows", "memory":sent});
    assert!(problems(&input).is_empty());
    let fp = convert(input);
    assert_number_eq(&native_number(&fp, "memory"), &sent);
}

pub(super) fn legal_values_still_pass_and_survive_conversion_case_019() {
    let sent = json!(0.5);
    let input = json!({"name":"n","os":"windows", "memory":sent});
    assert!(problems(&input).is_empty());
    let fp = convert(input);
    assert_number_eq(&native_number(&fp, "memory"), &sent);
}

pub(super) fn legal_values_still_pass_and_survive_conversion_case_020() {
    let sent = json!(16);
    let input = json!({"name":"n","os":"windows", "memory":sent});
    assert!(problems(&input).is_empty());
    let fp = convert(input);
    assert_number_eq(&native_number(&fp, "memory"), &sent);
}

pub(super) fn legal_values_still_pass_and_survive_conversion_case_021() {
    let sent = json!(1.5);
    let input = json!({"name":"n","os":"windows", "devicePixelRatio":sent});
    assert!(problems(&input).is_empty());
    let fp = convert(input);
    assert_number_eq(&native_number(&fp, "devicePixelRatio"), &sent);
}

pub(super) fn legal_values_still_pass_and_survive_conversion_case_022() {
    let sent = json!(2.75);
    let input = json!({"name":"n","os":"windows", "devicePixelRatio":sent});
    assert!(problems(&input).is_empty());
    let fp = convert(input);
    assert_number_eq(&native_number(&fp, "devicePixelRatio"), &sent);
}

pub(super) fn legal_values_still_pass_and_survive_conversion_case_023() {
    let sent = json!(0);
    let input = json!({"name":"n","os":"windows", "mediaVideo":sent});
    assert!(problems(&input).is_empty());
    let fp = convert(input);
    assert_number_eq(&native_number(&fp, "mediaVideo"), &sent);
}

pub(super) fn legal_values_still_pass_and_survive_conversion_case_024() {
    let sent = json!(10);
    let input = json!({"name":"n","os":"windows", "maxTouchPoints":sent});
    assert!(problems(&input).is_empty());
    let fp = convert(input);
    assert_number_eq(&native_number(&fp, "maxTouchPoints"), &sent);
}

pub(super) fn non_numbers_and_out_of_range_stay_refused_case_025() {
    assert!(!problems(&json!({"name":"n","cores":json!(true)})).is_empty());
}

pub(super) fn non_numbers_and_out_of_range_stay_refused_case_026() {
    assert!(!problems(&json!({"name":"n","cores":json!("8")})).is_empty());
}

pub(super) fn non_numbers_and_out_of_range_stay_refused_case_027() {
    assert!(!problems(&numeric_record("cores", nonfinite("Infinity"))).is_empty());
}

pub(super) fn non_numbers_and_out_of_range_stay_refused_case_028() {
    assert!(!problems(&numeric_record("cores", nonfinite("NaN"))).is_empty());
}

pub(super) fn non_numbers_and_out_of_range_stay_refused_case_029() {
    assert!(!problems(&json!({"name":"n","cores":json!(-1)})).is_empty());
}

pub(super) fn non_numbers_and_out_of_range_stay_refused_case_030() {
    assert!(!problems(&json!({"name":"n","cores":json!(1000000)})).is_empty());
}

pub(super) fn omitted_and_null_still_mean_not_changing() {
    assert!(problems(&json!({"name":"n"})).is_empty());
    assert!(problems(&json!({"name":"n","cores":null,"mediaVideo":null,"mediaAudio":null,"mediaSpeakers":null,"maxTouchPoints":null,"seed":null,"memory":null,"devicePixelRatio":null})).is_empty());
}

pub(super) fn an_unprintable_integer_is_refused_not_crashed_case_032() {
    let input = json!({"name":"n", "cores":huge(5000, false)});
    let error = write_contract::require(Input::Json(&input), "profile", None)
        .expect_err("unprintable integer must be refused");
    assert!(matches!(error, write_contract::Error::Refused(_)));
    assert!(error.to_string().contains("bits"), "{error}");
}

pub(super) fn an_unprintable_integer_is_refused_not_crashed_case_033() {
    let input = json!({"name":"n", "seed":huge(5000, true)});
    let error = write_contract::require(Input::Json(&input), "profile", None)
        .expect_err("unprintable integer must be refused");
    assert!(matches!(error, write_contract::Error::Refused(_)));
    assert!(error.to_string().contains("bits"), "{error}");
}

pub(super) fn an_unprintable_integer_is_refused_not_crashed_case_034() {
    let input = json!({"name":"n", "name":huge(5000, false)});
    let error = write_contract::require(Input::Json(&input), "profile", None)
        .expect_err("unprintable integer must be refused");
    assert!(matches!(error, write_contract::Error::Refused(_)));
    assert!(error.to_string().contains("bits"), "{error}");
}

pub(super) fn a_secret_is_still_not_quoted_back() {
    let input = json!({"name":"n","proxy":{"host":"h","pass":huge(5000, false)}});
    let error = write_contract::require(Input::Json(&input), "profile", None)
        .expect_err("numeric credential must be refused");
    assert!(!error.to_string().contains("bits") && !error.to_string().contains("1000"));
}
