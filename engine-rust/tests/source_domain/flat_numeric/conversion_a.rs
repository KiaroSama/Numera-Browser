use crate::*;

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_036() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "cores":json!(1.25)});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("cores"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_037() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "cores":json!(true)});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("cores"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_038() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "cores":json!("8")});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("cores"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_039() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = numeric_record("cores", nonfinite("NaN"));
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("cores"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_040() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = numeric_record("cores", nonfinite("Infinity"));
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("cores"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_041() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "cores":json!(-1)});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("cores"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_042() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "memory":json!(1.25)});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("memory"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_043() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "memory":json!(true)});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("memory"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_044() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "memory":json!("8")});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("memory"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_045() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = numeric_record("memory", nonfinite("NaN"));
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("memory"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_046() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = numeric_record("memory", nonfinite("Infinity"));
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("memory"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_047() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "memory":json!(-1)});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("memory"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_048() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "mediaVideo":json!(1.25)});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("mediaVideo"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_049() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "mediaVideo":json!(true)});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("mediaVideo"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_050() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "mediaVideo":json!("8")});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("mediaVideo"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_051() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = numeric_record("mediaVideo", nonfinite("NaN"));
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("mediaVideo"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_052() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = numeric_record("mediaVideo", nonfinite("Infinity"));
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("mediaVideo"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_053() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "mediaVideo":json!(-1)});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("mediaVideo"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_054() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "mediaAudio":json!(1.25)});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("mediaAudio"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_055() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "mediaAudio":json!(true)});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("mediaAudio"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_056() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "mediaAudio":json!("8")});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("mediaAudio"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_057() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = numeric_record("mediaAudio", nonfinite("NaN"));
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("mediaAudio"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_058() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = numeric_record("mediaAudio", nonfinite("Infinity"));
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("mediaAudio"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}

pub(super) fn the_server_conversion_refuses_a_number_it_would_change_case_059() {
    let temporary = common::TempDirectory::new("source-flat-conversion").expect("temporary root");
    let input = json!({"name":"n", "mediaAudio":json!(-1)});
    let before = input.clone();
    let store =
        numera_core::storage::dashboard::DashboardStore::new(temporary.path().to_owned(), None);
    let error = store
        .save(input.clone(), Default::default(), None, None, 1000.0)
        .expect_err("conversion door must refuse");
    assert!(error.to_string().contains("mediaAudio"), "{error}");
    assert_eq!(input, before, "caller input changed");
    assert!(json_files(temporary.path(), "profiles").is_empty());
    assert!(json_files(temporary.path(), "dashboard").is_empty());
}
