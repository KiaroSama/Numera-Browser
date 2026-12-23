use crate::*;

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_060() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "mediaSpeakers":json!(1.25)});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("mediaSpeakers"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_061() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "mediaSpeakers":json!(true)});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("mediaSpeakers"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_062() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "mediaSpeakers":json!("8")});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("mediaSpeakers"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_063() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = numeric_record("mediaSpeakers", nonfinite("NaN"));
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("mediaSpeakers"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_064() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = numeric_record("mediaSpeakers", nonfinite("Infinity"));
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("mediaSpeakers"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_065() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "mediaSpeakers":json!(-1)});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("mediaSpeakers"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_066() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "maxTouchPoints":json!(1.25)});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("maxTouchPoints"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_067() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "maxTouchPoints":json!(true)});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("maxTouchPoints"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_068() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "maxTouchPoints":json!("8")});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("maxTouchPoints"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_069() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = numeric_record("maxTouchPoints", nonfinite("NaN"));
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("maxTouchPoints"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_070() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = numeric_record("maxTouchPoints", nonfinite("Infinity"));
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("maxTouchPoints"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_071() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "maxTouchPoints":json!(-1)});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("maxTouchPoints"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_072() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "devicePixelRatio":json!(true)});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("devicePixelRatio"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_073() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "devicePixelRatio":json!("8")});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("devicePixelRatio"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_074() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = numeric_record("devicePixelRatio", nonfinite("NaN"));
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("devicePixelRatio"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_075() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = numeric_record("devicePixelRatio", nonfinite("Infinity"));
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("devicePixelRatio"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_076() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "devicePixelRatio":json!(-1)});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("devicePixelRatio"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_077() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "seed":json!(1.25)});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("seed"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_078() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "seed":json!(true)});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("seed"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_079() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "seed":json!("8")});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("seed"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_080() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = numeric_record("seed", nonfinite("NaN"));
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("seed"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_081() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = numeric_record("seed", nonfinite("Infinity"));
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("seed"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_082() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "seed":json!(-1)});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("seed"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_core_conversion_stays_tolerant_for_legacy_readers() {
    let mut input = json!({"name":"legacy","cores":"8","memory":null});
    input["mediaVideo"] = nonfinite("NaN");
    let fp = convert(input).fingerprint;
    assert_eq!(fp.hardware_concurrency, 8);
    assert_eq!(fp.device_memory, json!(16));
    assert_eq!(fp.cameras, 1);
}
