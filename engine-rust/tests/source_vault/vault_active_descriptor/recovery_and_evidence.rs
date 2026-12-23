use super::*;

source_test!(
    missing_password_preserves_evidence_case_037,
    "tests/test_vault_active_descriptor.py::test_missing_password_preserves_evidence[enable-absent]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "absent", "new", false);
        let before = snapshot(root);
        assert!(recovery::recover(root, None, None).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    missing_password_preserves_evidence_case_038,
    "tests/test_vault_active_descriptor.py::test_missing_password_preserves_evidence[enable-new]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "new", "new", false);
        let before = snapshot(root);
        assert!(recovery::recover(root, None, None).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    missing_password_preserves_evidence_case_039,
    "tests/test_vault_active_descriptor.py::test_missing_password_preserves_evidence[rotate-old]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "old", "new", false);
        let before = snapshot(root);
        assert!(recovery::recover(root, None, None).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    missing_password_preserves_evidence_case_040,
    "tests/test_vault_active_descriptor.py::test_missing_password_preserves_evidence[rotate-new]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "new", "new", false);
        let before = snapshot(root);
        assert!(recovery::recover(root, None, None).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    successful_save_callback_must_really_persist_the_expected_descriptor_case_041,
    "tests/test_vault_active_descriptor.py::test_successful_save_callback_must_really_persist_the_expected_descriptor[noop-enable-absent]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "absent", "new", true);
        let before = snapshot(root);
        let error = testing::with_observer(
            move |event| {
                if event.operation == "before-config" {
                    return Ok(Action::Skip);
                }
                Ok(Action::Continue)
            },
            || recover(root),
        )
        .expect_err("invalid persisted descriptor must refuse");
        assert!(!error.to_string().is_empty());
        assert_eq!(snapshot(root), before);
        assert!(recover(root).expect("retry"));
        prove(root, NEW, &active(root));
    }
);
source_test!(
    successful_save_callback_must_really_persist_the_expected_descriptor_case_042,
    "tests/test_vault_active_descriptor.py::test_successful_save_callback_must_really_persist_the_expected_descriptor[noop-rotate-old]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "old", "new", true);
        let before = snapshot(root);
        let error = testing::with_observer(
            move |event| {
                if event.operation == "before-config" {
                    return Ok(Action::Skip);
                }
                Ok(Action::Continue)
            },
            || recover(root),
        )
        .expect_err("invalid persisted descriptor must refuse");
        assert!(!error.to_string().is_empty());
        assert_eq!(snapshot(root), before);
        assert!(recover(root).expect("retry"));
        prove(root, NEW, &active(root));
    }
);
source_test!(
    successful_save_callback_must_really_persist_the_expected_descriptor_case_043,
    "tests/test_vault_active_descriptor.py::test_successful_save_callback_must_really_persist_the_expected_descriptor[damaged-verifier-enable-absent]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "absent", "new", true);
        let before = snapshot(root);
        let error = testing::with_observer(
            move |event| {
                if event.operation == "after-config" {
                    let mut config: Value = serde_json::from_slice(&fs::read(&event.path)?)
                        .map_err(io::Error::other)?;
                    config["vault"]["verifier"] = "damaged-after-save".into();
                    fs::write(
                        &event.path,
                        serde_json::to_vec(&config).map_err(io::Error::other)?,
                    )?;
                }
                Ok(Action::Continue)
            },
            || recover(root),
        )
        .expect_err("invalid persisted descriptor must refuse");
        assert!(!error.to_string().is_empty());
        assert_eq!(snapshot(root), before);
        assert!(recover(root).expect("retry"));
        prove(root, NEW, &active(root));
    }
);
source_test!(
    successful_save_callback_must_really_persist_the_expected_descriptor_case_044,
    "tests/test_vault_active_descriptor.py::test_successful_save_callback_must_really_persist_the_expected_descriptor[damaged-verifier-rotate-old]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "old", "new", true);
        let before = snapshot(root);
        let error = testing::with_observer(
            move |event| {
                if event.operation == "after-config" {
                    let mut config: Value = serde_json::from_slice(&fs::read(&event.path)?)
                        .map_err(io::Error::other)?;
                    config["vault"]["verifier"] = "damaged-after-save".into();
                    fs::write(
                        &event.path,
                        serde_json::to_vec(&config).map_err(io::Error::other)?,
                    )?;
                }
                Ok(Action::Continue)
            },
            || recover(root),
        )
        .expect_err("invalid persisted descriptor must refuse");
        assert!(!error.to_string().is_empty());
        assert_eq!(snapshot(root), before);
        assert!(recover(root).expect("retry"));
        prove(root, NEW, &active(root));
    }
);
source_test!(
    invalid_utf8_refuses_without_losing_recovery_evidence_case_045,
    "tests/test_vault_active_descriptor.py::test_invalid_utf8_refuses_without_losing_recovery_evidence[vault-migration.json]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "new", "new", false);
        fs::write(root.join("vault-migration.json"), [0xff, 0xfe]).expect("invalid UTF8");
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    invalid_utf8_refuses_without_losing_recovery_evidence_case_046,
    "tests/test_vault_active_descriptor.py::test_invalid_utf8_refuses_without_losing_recovery_evidence[proxies.json]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "new", "new", false);
        fs::write(root.join("proxies.json"), [0xff, 0xfe]).expect("invalid UTF8");
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    journal_unlink_failure_is_not_silently_reported_as_completion,
    "tests/test_vault_active_descriptor.py::test_journal_unlink_failure_is_not_silently_reported_as_completion",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "new", "new", false);
        let error = testing::with_observer(
            error_at("before-cleanup", "vault-migration.json", 13),
            || recover(root),
        )
        .expect_err("cleanup failure");
        assert!(error.to_string().contains("cleanup"), "{error}");
        assert!(root.join("vault-migration.json").exists());
        prove(root, NEW, &active(root));
        assert!(recover(root).expect("retry cleanup"));
        prove(root, NEW, &active(root));
    }
);
source_test!(
    damaged_config_is_not_treated_as_an_empty_fresh_install_case_048,
    "tests/test_vault_active_descriptor.py::test_damaged_config_is_not_treated_as_an_empty_fresh_install[\\xff]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "absent", "new", true);
        fs::write(root.join("config.json"), vec![0xff]).expect("damaged config");
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    damaged_config_is_not_treated_as_an_empty_fresh_install_case_049,
    "tests/test_vault_active_descriptor.py::test_damaged_config_is_not_treated_as_an_empty_fresh_install[{bad]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "absent", "new", true);
        fs::write(root.join("config.json"), b"{bad").expect("damaged config");
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    damaged_config_is_not_treated_as_an_empty_fresh_install_case_050,
    "tests/test_vault_active_descriptor.py::test_damaged_config_is_not_treated_as_an_empty_fresh_install[[]]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "absent", "new", true);
        fs::write(root.join("config.json"), b"[]").expect("damaged config");
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    damaged_config_is_not_treated_as_an_empty_fresh_install_case_051,
    "tests/test_vault_active_descriptor.py::test_damaged_config_is_not_treated_as_an_empty_fresh_install[null]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "absent", "new", true);
        fs::write(root.join("config.json"), b"null").expect("damaged config");
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    abrupt_exit_can_recover_all_three_sites_and_reopen_twice_case_052,
    "tests/test_vault_active_descriptor.py::test_abrupt_exit_can_recover_all_three_sites_and_reopen_twice[before-recovery]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "old", "old", true);
        crash(root, "recover", "before-recovery");
        recover(root).expect("recover owned abrupt exit");
        prove(root, NEW, &active(root));
        for _ in 0..2 {
            assert!(!recover(root).expect("second reopen"));
            prove(root, NEW, &active(root));
        }
    }
);
source_test!(
    abrupt_exit_can_recover_all_three_sites_and_reopen_twice_case_053,
    "tests/test_vault_active_descriptor.py::test_abrupt_exit_can_recover_all_three_sites_and_reopen_twice[profiles]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "old", "old", true);
        crash(root, "recover", "profiles");
        recover(root).expect("recover owned abrupt exit");
        prove(root, NEW, &active(root));
        for _ in 0..2 {
            assert!(!recover(root).expect("second reopen"));
            prove(root, NEW, &active(root));
        }
    }
);
source_test!(
    abrupt_exit_can_recover_all_three_sites_and_reopen_twice_case_054,
    "tests/test_vault_active_descriptor.py::test_abrupt_exit_can_recover_all_three_sites_and_reopen_twice[dashboard]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "old", "old", true);
        crash(root, "recover", "dashboard");
        recover(root).expect("recover owned abrupt exit");
        prove(root, NEW, &active(root));
        for _ in 0..2 {
            assert!(!recover(root).expect("second reopen"));
            prove(root, NEW, &active(root));
        }
    }
);
source_test!(
    abrupt_exit_can_recover_all_three_sites_and_reopen_twice_case_055,
    "tests/test_vault_active_descriptor.py::test_abrupt_exit_can_recover_all_three_sites_and_reopen_twice[proxies.json]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "old", "old", true);
        crash(root, "recover", "proxies.json");
        recover(root).expect("recover owned abrupt exit");
        prove(root, NEW, &active(root));
        for _ in 0..2 {
            assert!(!recover(root).expect("second reopen"));
            prove(root, NEW, &active(root));
        }
    }
);
source_test!(
    abrupt_exit_can_recover_all_three_sites_and_reopen_twice_case_056,
    "tests/test_vault_active_descriptor.py::test_abrupt_exit_can_recover_all_three_sites_and_reopen_twice[before-config]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "old", "old", true);
        crash(root, "recover", "before-config");
        recover(root).expect("recover owned abrupt exit");
        prove(root, NEW, &active(root));
        for _ in 0..2 {
            assert!(!recover(root).expect("second reopen"));
            prove(root, NEW, &active(root));
        }
    }
);
source_test!(
    abrupt_exit_can_recover_all_three_sites_and_reopen_twice_case_057,
    "tests/test_vault_active_descriptor.py::test_abrupt_exit_can_recover_all_three_sites_and_reopen_twice[after-config]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "old", "old", true);
        crash(root, "recover", "after-config");
        recover(root).expect("recover owned abrupt exit");
        prove(root, NEW, &active(root));
        for _ in 0..2 {
            assert!(!recover(root).expect("second reopen"));
            prove(root, NEW, &active(root));
        }
    }
);
source_test!(
    abrupt_exit_can_recover_all_three_sites_and_reopen_twice_case_058,
    "tests/test_vault_active_descriptor.py::test_abrupt_exit_can_recover_all_three_sites_and_reopen_twice[before-config-sync]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "old", "old", true);
        crash(root, "recover", "before-config-sync");
        recover(root).expect("recover owned abrupt exit");
        prove(root, NEW, &active(root));
        for _ in 0..2 {
            assert!(!recover(root).expect("second reopen"));
            prove(root, NEW, &active(root));
        }
    }
);
source_test!(
    abrupt_exit_can_recover_all_three_sites_and_reopen_twice_case_059,
    "tests/test_vault_active_descriptor.py::test_abrupt_exit_can_recover_all_three_sites_and_reopen_twice[after-config-sync]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "old", "old", true);
        crash(root, "recover", "after-config-sync");
        recover(root).expect("recover owned abrupt exit");
        prove(root, NEW, &active(root));
        for _ in 0..2 {
            assert!(!recover(root).expect("second reopen"));
            prove(root, NEW, &active(root));
        }
    }
);
source_test!(
    abrupt_exit_can_recover_all_three_sites_and_reopen_twice_case_060,
    "tests/test_vault_active_descriptor.py::test_abrupt_exit_can_recover_all_three_sites_and_reopen_twice[before-cleanup]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "old", "old", true);
        crash(root, "recover", "before-cleanup");
        recover(root).expect("recover owned abrupt exit");
        prove(root, NEW, &active(root));
        for _ in 0..2 {
            assert!(!recover(root).expect("second reopen"));
            prove(root, NEW, &active(root));
        }
    }
);
source_test!(
    abrupt_exit_can_recover_all_three_sites_and_reopen_twice_case_061,
    "tests/test_vault_active_descriptor.py::test_abrupt_exit_can_recover_all_three_sites_and_reopen_twice[after-cleanup]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "old", "old", true);
        crash(root, "recover", "after-cleanup");
        recover(root).expect("recover owned abrupt exit");
        prove(root, NEW, &active(root));
        for _ in 0..2 {
            assert!(!recover(root).expect("second reopen"));
            prove(root, NEW, &active(root));
        }
    }
);
