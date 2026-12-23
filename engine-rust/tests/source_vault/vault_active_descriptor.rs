use super::*;
source_test!(
    rotation_never_confirms_or_overwrites_a_damaged_active_descriptor_case_000,
    "tests/test_vault_active_descriptor.py::test_rotation_never_confirms_or_overwrites_a_damaged_active_descriptor[False-bad-verifier]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "bad-verifier", "new", false);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    rotation_never_confirms_or_overwrites_a_damaged_active_descriptor_case_001,
    "tests/test_vault_active_descriptor.py::test_rotation_never_confirms_or_overwrites_a_damaged_active_descriptor[False-missing-verifier]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "missing-verifier", "new", false);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    rotation_never_confirms_or_overwrites_a_damaged_active_descriptor_case_002,
    "tests/test_vault_active_descriptor.py::test_rotation_never_confirms_or_overwrites_a_damaged_active_descriptor[False-foreign]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "foreign", "new", false);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    rotation_never_confirms_or_overwrites_a_damaged_active_descriptor_case_003,
    "tests/test_vault_active_descriptor.py::test_rotation_never_confirms_or_overwrites_a_damaged_active_descriptor[False-false]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "false", "new", false);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    rotation_never_confirms_or_overwrites_a_damaged_active_descriptor_case_004,
    "tests/test_vault_active_descriptor.py::test_rotation_never_confirms_or_overwrites_a_damaged_active_descriptor[False-list]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "list", "new", false);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    rotation_never_confirms_or_overwrites_a_damaged_active_descriptor_case_005,
    "tests/test_vault_active_descriptor.py::test_rotation_never_confirms_or_overwrites_a_damaged_active_descriptor[False-dict]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "dict", "new", false);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    rotation_never_confirms_or_overwrites_a_damaged_active_descriptor_case_006,
    "tests/test_vault_active_descriptor.py::test_rotation_never_confirms_or_overwrites_a_damaged_active_descriptor[False-null]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "null", "new", false);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    rotation_never_confirms_or_overwrites_a_damaged_active_descriptor_case_007,
    "tests/test_vault_active_descriptor.py::test_rotation_never_confirms_or_overwrites_a_damaged_active_descriptor[False-absent]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "absent", "new", false);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    rotation_never_confirms_or_overwrites_a_damaged_active_descriptor_case_008,
    "tests/test_vault_active_descriptor.py::test_rotation_never_confirms_or_overwrites_a_damaged_active_descriptor[True-bad-verifier]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "bad-verifier", "new", true);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    rotation_never_confirms_or_overwrites_a_damaged_active_descriptor_case_009,
    "tests/test_vault_active_descriptor.py::test_rotation_never_confirms_or_overwrites_a_damaged_active_descriptor[True-missing-verifier]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "missing-verifier", "new", true);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    rotation_never_confirms_or_overwrites_a_damaged_active_descriptor_case_010,
    "tests/test_vault_active_descriptor.py::test_rotation_never_confirms_or_overwrites_a_damaged_active_descriptor[True-foreign]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "foreign", "new", true);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    rotation_never_confirms_or_overwrites_a_damaged_active_descriptor_case_011,
    "tests/test_vault_active_descriptor.py::test_rotation_never_confirms_or_overwrites_a_damaged_active_descriptor[True-false]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "false", "new", true);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    rotation_never_confirms_or_overwrites_a_damaged_active_descriptor_case_012,
    "tests/test_vault_active_descriptor.py::test_rotation_never_confirms_or_overwrites_a_damaged_active_descriptor[True-list]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "list", "new", true);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    rotation_never_confirms_or_overwrites_a_damaged_active_descriptor_case_013,
    "tests/test_vault_active_descriptor.py::test_rotation_never_confirms_or_overwrites_a_damaged_active_descriptor[True-dict]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "dict", "new", true);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    rotation_never_confirms_or_overwrites_a_damaged_active_descriptor_case_014,
    "tests/test_vault_active_descriptor.py::test_rotation_never_confirms_or_overwrites_a_damaged_active_descriptor[True-null]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "null", "new", true);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    rotation_never_confirms_or_overwrites_a_damaged_active_descriptor_case_015,
    "tests/test_vault_active_descriptor.py::test_rotation_never_confirms_or_overwrites_a_damaged_active_descriptor[True-absent]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "absent", "new", true);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    enable_checks_config_before_both_plaintext_and_cleanup_paths_case_016,
    "tests/test_vault_active_descriptor.py::test_enable_checks_config_before_both_plaintext_and_cleanup_paths[False-old]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "old", "new", false);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    enable_checks_config_before_both_plaintext_and_cleanup_paths_case_017,
    "tests/test_vault_active_descriptor.py::test_enable_checks_config_before_both_plaintext_and_cleanup_paths[False-foreign]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "foreign", "new", false);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    enable_checks_config_before_both_plaintext_and_cleanup_paths_case_018,
    "tests/test_vault_active_descriptor.py::test_enable_checks_config_before_both_plaintext_and_cleanup_paths[False-bad-verifier]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "bad-verifier", "new", false);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    enable_checks_config_before_both_plaintext_and_cleanup_paths_case_019,
    "tests/test_vault_active_descriptor.py::test_enable_checks_config_before_both_plaintext_and_cleanup_paths[False-false]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "false", "new", false);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    enable_checks_config_before_both_plaintext_and_cleanup_paths_case_020,
    "tests/test_vault_active_descriptor.py::test_enable_checks_config_before_both_plaintext_and_cleanup_paths[False-list]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "list", "new", false);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    enable_checks_config_before_both_plaintext_and_cleanup_paths_case_021,
    "tests/test_vault_active_descriptor.py::test_enable_checks_config_before_both_plaintext_and_cleanup_paths[False-dict]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "dict", "new", false);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    enable_checks_config_before_both_plaintext_and_cleanup_paths_case_022,
    "tests/test_vault_active_descriptor.py::test_enable_checks_config_before_both_plaintext_and_cleanup_paths[True-old]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "old", "new", true);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    enable_checks_config_before_both_plaintext_and_cleanup_paths_case_023,
    "tests/test_vault_active_descriptor.py::test_enable_checks_config_before_both_plaintext_and_cleanup_paths[True-foreign]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "foreign", "new", true);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    enable_checks_config_before_both_plaintext_and_cleanup_paths_case_024,
    "tests/test_vault_active_descriptor.py::test_enable_checks_config_before_both_plaintext_and_cleanup_paths[True-bad-verifier]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "bad-verifier", "new", true);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    enable_checks_config_before_both_plaintext_and_cleanup_paths_case_025,
    "tests/test_vault_active_descriptor.py::test_enable_checks_config_before_both_plaintext_and_cleanup_paths[True-false]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "false", "new", true);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    enable_checks_config_before_both_plaintext_and_cleanup_paths_case_026,
    "tests/test_vault_active_descriptor.py::test_enable_checks_config_before_both_plaintext_and_cleanup_paths[True-list]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "list", "new", true);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    enable_checks_config_before_both_plaintext_and_cleanup_paths_case_027,
    "tests/test_vault_active_descriptor.py::test_enable_checks_config_before_both_plaintext_and_cleanup_paths[True-dict]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "dict", "new", true);
        let before = snapshot(root);
        assert!(recover(root).is_err());
        assert_eq!(snapshot(root), before);
    }
);
source_test!(
    valid_transitions_preserve_all_values_and_reopen_twice_case_028,
    "tests/test_vault_active_descriptor.py::test_valid_transitions_preserve_all_values_and_reopen_twice[enable-absent-new-False]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "absent", "new", false);
        assert!(recover(root).expect("valid recovery"));
        prove(root, NEW, &active(root));
        for _ in 0..2 {
            assert!(!recover(root).expect("idempotent reopen"));
            prove(root, NEW, &active(root));
        }
        assert_eq!(read(root, "profiles/p1.json")["id"], "p1");
        assert_eq!(read(root, "proxies.json")[0]["id"], "pool");
    }
);
source_test!(
    valid_transitions_preserve_all_values_and_reopen_twice_case_029,
    "tests/test_vault_active_descriptor.py::test_valid_transitions_preserve_all_values_and_reopen_twice[enable-absent-new-True]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "absent", "new", true);
        assert!(recover(root).expect("valid recovery"));
        prove(root, NEW, &active(root));
        for _ in 0..2 {
            assert!(!recover(root).expect("idempotent reopen"));
            prove(root, NEW, &active(root));
        }
        assert_eq!(read(root, "profiles/p1.json")["id"], "p1");
        assert_eq!(read(root, "proxies.json")[0]["id"], "pool");
    }
);
source_test!(
    valid_transitions_preserve_all_values_and_reopen_twice_case_030,
    "tests/test_vault_active_descriptor.py::test_valid_transitions_preserve_all_values_and_reopen_twice[enable-null-new-True]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "null", "new", true);
        assert!(recover(root).expect("valid recovery"));
        prove(root, NEW, &active(root));
        for _ in 0..2 {
            assert!(!recover(root).expect("idempotent reopen"));
            prove(root, NEW, &active(root));
        }
        assert_eq!(read(root, "profiles/p1.json")["id"], "p1");
        assert_eq!(read(root, "proxies.json")[0]["id"], "pool");
    }
);
source_test!(
    valid_transitions_preserve_all_values_and_reopen_twice_case_031,
    "tests/test_vault_active_descriptor.py::test_valid_transitions_preserve_all_values_and_reopen_twice[enable-new-new-False]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "new", "new", false);
        assert!(recover(root).expect("valid recovery"));
        prove(root, NEW, &active(root));
        for _ in 0..2 {
            assert!(!recover(root).expect("idempotent reopen"));
            prove(root, NEW, &active(root));
        }
        assert_eq!(read(root, "profiles/p1.json")["id"], "p1");
        assert_eq!(read(root, "proxies.json")[0]["id"], "pool");
    }
);
source_test!(
    valid_transitions_preserve_all_values_and_reopen_twice_case_032,
    "tests/test_vault_active_descriptor.py::test_valid_transitions_preserve_all_values_and_reopen_twice[enable-new-new-True]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "enable", "new", "new", true);
        assert!(recover(root).expect("valid recovery"));
        prove(root, NEW, &active(root));
        for _ in 0..2 {
            assert!(!recover(root).expect("idempotent reopen"));
            prove(root, NEW, &active(root));
        }
        assert_eq!(read(root, "profiles/p1.json")["id"], "p1");
        assert_eq!(read(root, "proxies.json")[0]["id"], "pool");
    }
);
source_test!(
    valid_transitions_preserve_all_values_and_reopen_twice_case_033,
    "tests/test_vault_active_descriptor.py::test_valid_transitions_preserve_all_values_and_reopen_twice[rotate-old-old-False]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "old", "old", false);
        assert!(recover(root).expect("valid recovery"));
        prove(root, NEW, &active(root));
        for _ in 0..2 {
            assert!(!recover(root).expect("idempotent reopen"));
            prove(root, NEW, &active(root));
        }
        assert_eq!(read(root, "profiles/p1.json")["id"], "p1");
        assert_eq!(read(root, "proxies.json")[0]["id"], "pool");
    }
);
source_test!(
    valid_transitions_preserve_all_values_and_reopen_twice_case_034,
    "tests/test_vault_active_descriptor.py::test_valid_transitions_preserve_all_values_and_reopen_twice[rotate-old-old-True]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "old", "old", true);
        assert!(recover(root).expect("valid recovery"));
        prove(root, NEW, &active(root));
        for _ in 0..2 {
            assert!(!recover(root).expect("idempotent reopen"));
            prove(root, NEW, &active(root));
        }
        assert_eq!(read(root, "profiles/p1.json")["id"], "p1");
        assert_eq!(read(root, "proxies.json")[0]["id"], "pool");
    }
);
source_test!(
    valid_transitions_preserve_all_values_and_reopen_twice_case_035,
    "tests/test_vault_active_descriptor.py::test_valid_transitions_preserve_all_values_and_reopen_twice[rotate-new-new-False]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "new", "new", false);
        assert!(recover(root).expect("valid recovery"));
        prove(root, NEW, &active(root));
        for _ in 0..2 {
            assert!(!recover(root).expect("idempotent reopen"));
            prove(root, NEW, &active(root));
        }
        assert_eq!(read(root, "profiles/p1.json")["id"], "p1");
        assert_eq!(read(root, "proxies.json")[0]["id"], "pool");
    }
);
source_test!(
    valid_transitions_preserve_all_values_and_reopen_twice_case_036,
    "tests/test_vault_active_descriptor.py::test_valid_transitions_preserve_all_values_and_reopen_twice[rotate-new-old-True]",
    {
        let temp = common::TempDirectory::new("source-vault").expect("temporary root");
        let root = temp.path();
        setup(root, "rotate", "new", "old", true);
        assert!(recover(root).expect("valid recovery"));
        prove(root, NEW, &active(root));
        for _ in 0..2 {
            assert!(!recover(root).expect("idempotent reopen"));
            prove(root, NEW, &active(root));
        }
        assert_eq!(read(root, "profiles/p1.json")["id"], "p1");
        assert_eq!(read(root, "proxies.json")[0]["id"], "pool");
    }
);

#[path = "vault_active_descriptor/recovery_and_evidence.rs"]
mod recovery_and_evidence;
