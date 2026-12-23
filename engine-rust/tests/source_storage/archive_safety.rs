use super::*;
source_test!(
    a_normal_backup_still_round_trips,
    "tests/test_archive_safety.py::test_a_normal_backup_still_round_trips",
    {
        let temp = temp();
        let root = temp.path();
        let p = saved(root, "alpha", 1);
        let ud = store(root).user_data_path(&p.id).expect("session");
        fs::create_dir_all(ud.join("Default")).expect("Default");
        fs::write(ud.join("Default/Cookies"), b"jar").expect("cookies");
        let zip = root.join("backup.zip");
        store(root)
            .backup(&p.id, &zip, "source-storage-host")
            .expect("backup");
        let other = root.join("restored");
        let back = store(&other)
            .restore(&zip, false, "source-storage-host", 1001.0)
            .expect("restore");
        assert_eq!(back.name, "alpha");
        assert_eq!(
            fs::read(
                store(&other)
                    .user_data_path(&back.id)
                    .expect("restored session")
                    .join("Default/Cookies")
            )
            .expect("restored cookies"),
            b"jar"
        );
    }
);
source_test!(
    a_parent_traversal_member_is_refused,
    "tests/test_archive_safety.py::test_a_parent_traversal_member_is_refused",
    {
        let temp = temp();
        let root = temp.path();
        let zip = root.join("evil.zip");
        let before = store(root)
            .list(1000.0)
            .expect("before")
            .into_iter()
            .map(|p| p.id)
            .collect::<BTreeSet<_>>();
        archived_profile(&zip, &[("user-data/../../../pwned.txt", b"x")]);
        let error = store(root)
            .restore(&zip, false, "source-storage-host", 1001.0)
            .err()
            .expect("unsafe member refusal");
        assert!(
            error.to_string().to_lowercase().contains("escape")
                || error.to_string().to_lowercase().contains("drive"),
            "{error}"
        );
        assert_eq!(
            store(root)
                .list(1002.0)
                .expect("after")
                .into_iter()
                .map(|p| p.id)
                .collect::<BTreeSet<_>>(),
            before
        );
        assert!(!root.join("pwned.txt").exists());
        assert!(!root.parent().expect("parent").join("pwned.txt").exists());
    }
);
source_test!(
    a_leading_slash_is_neutralised_rather_than_escaping,
    "tests/test_archive_safety.py::test_a_leading_slash_is_neutralised_rather_than_escaping",
    {
        let temp = temp();
        let root = temp.path();
        let zip = root.join("odd.zip");
        archived_profile(&zip, &[("user-data//etc/pwned", b"x")]);
        let data = root.join("data");
        let p = store(&data)
            .restore(&zip, false, "source-storage-host", 1000.0)
            .expect("restore");
        assert!(
            store(&data)
                .user_data_path(&p.id)
                .expect("session")
                .join("etc/pwned")
                .is_file()
        );
        assert!(!root.join("etc").exists());
    }
);
source_test!(
    a_windows_drive_member_is_refused,
    "tests/test_archive_safety.py::test_a_windows_drive_member_is_refused",
    {
        let temp = temp();
        let root = temp.path();
        let zip = root.join("evil.zip");
        let before = store(root)
            .list(1000.0)
            .expect("before")
            .into_iter()
            .map(|p| p.id)
            .collect::<BTreeSet<_>>();
        archived_profile(&zip, &[("user-data/C:/pwned.txt", b"x")]);
        let error = store(root)
            .restore(&zip, false, "source-storage-host", 1001.0)
            .err()
            .expect("unsafe member refusal");
        assert!(
            error.to_string().to_lowercase().contains("escape")
                || error.to_string().to_lowercase().contains("drive"),
            "{error}"
        );
        assert_eq!(
            store(root)
                .list(1002.0)
                .expect("after")
                .into_iter()
                .map(|p| p.id)
                .collect::<BTreeSet<_>>(),
            before
        );
        assert!(!root.join("pwned.txt").exists());
        assert!(!root.parent().expect("parent").join("pwned.txt").exists());
    }
);
source_test!(
    a_hostile_archive_leaves_no_half_written_profile,
    "tests/test_archive_safety.py::test_a_hostile_archive_leaves_no_half_written_profile",
    {
        let temp = temp();
        let root = temp.path();
        let zip = root.join("evil.zip");
        let before = store(root)
            .list(1000.0)
            .expect("before")
            .into_iter()
            .map(|p| p.id)
            .collect::<BTreeSet<_>>();
        archived_profile(
            &zip,
            &[
                ("user-data/Default/ok.txt", b"fine"),
                ("user-data/../../../pwned.txt", b"x"),
            ],
        );
        let error = store(root)
            .restore(&zip, false, "source-storage-host", 1001.0)
            .err()
            .expect("unsafe member refusal");
        assert!(
            error.to_string().to_lowercase().contains("escape")
                || error.to_string().to_lowercase().contains("drive"),
            "{error}"
        );
        assert_eq!(
            store(root)
                .list(1002.0)
                .expect("after")
                .into_iter()
                .map(|p| p.id)
                .collect::<BTreeSet<_>>(),
            before
        );
        assert!(!root.join("pwned.txt").exists());
        assert!(!root.parent().expect("parent").join("pwned.txt").exists());
    }
);
source_test!(
    a_malformed_profile_json_is_a_clear_error,
    "tests/test_archive_safety.py::test_a_malformed_profile_json_is_a_clear_error",
    {
        let temp = temp();
        let root = temp.path();
        let zip = root.join("bad.zip");
        archive(&zip, None, &[("profile.json", b"{ not json")]);
        assert!(
            store(root)
                .restore(&zip, false, "source-storage-host", 1000.0)
                .is_err()
        );
    }
);
source_test!(
    an_archive_with_no_profile_json_is_a_clear_error,
    "tests/test_archive_safety.py::test_an_archive_with_no_profile_json_is_a_clear_error",
    {
        let temp = temp();
        let root = temp.path();
        let zip = root.join("bad.zip");
        archive(&zip, None, &[("user-data/Default/x", b"x")]);
        assert!(
            store(root)
                .restore(&zip, false, "source-storage-host", 1000.0)
                .is_err()
        );
    }
);
source_test!(
    restore_replaces_the_session_rather_than_merging_into_it,
    "tests/test_archive_safety.py::test_restore_replaces_the_session_rather_than_merging_into_it",
    {
        let temp = temp();
        let root = temp.path();
        let p = saved(root, "alpha", 1);
        let ud = store(root).user_data_path(&p.id).expect("session");
        fs::write(ud.join("stale.txt"), b"from old session").expect("stale");
        let zip = root.join("b.zip");
        archive(
            &zip,
            Some(serde_json::to_value(&p).expect("profile")),
            &[("user-data/fresh.txt", b"new")],
        );
        store(root)
            .restore(&zip, false, "source-storage-host", 1001.0)
            .expect("restore");
        assert!(ud.join("fresh.txt").exists());
        assert!(!ud.join("stale.txt").exists());
    }
);
source_test!(
    a_sibling_prefix_member_cannot_escape_the_extension_folder,
    "tests/test_archive_safety.py::test_a_sibling_prefix_member_cannot_escape_the_extension_folder",
    {
        let temp = temp();
        let root = temp.path();
        let dest = root.join("ext");
        fs::create_dir(&dest).expect("extension folder");
        let zip = root.join("e.zip");
        archive(
            &zip,
            None,
            &[
                ("manifest.json", br#"{"name":"x","version":"1"}"#),
                ("../ext-evil/pwned.txt", b"console.log(1)"),
            ],
        );
        let result = numera_core::storage::extension_package::unpack(
            &fs::read(&zip).expect("zip bytes"),
            &dest,
            false,
        );
        let error = result.expect_err("escape refusal");
        assert!(error.to_string().contains("outside the folder"), "{error}");
        assert!(!root.join("ext-evil").exists());
        assert!(!root.join("pwned.txt").exists());
    }
);
source_test!(
    a_parent_traversal_member_cannot_escape_the_extension_folder,
    "tests/test_archive_safety.py::test_a_parent_traversal_member_cannot_escape_the_extension_folder",
    {
        let temp = temp();
        let root = temp.path();
        let dest = root.join("ext");
        fs::create_dir(&dest).expect("extension folder");
        let zip = root.join("e.zip");
        archive(
            &zip,
            None,
            &[
                ("manifest.json", br#"{"name":"x","version":"1"}"#),
                ("../../pwned.txt", b"console.log(1)"),
            ],
        );
        let result = numera_core::storage::extension_package::unpack(
            &fs::read(&zip).expect("zip bytes"),
            &dest,
            false,
        );
        let error = result.expect_err("escape refusal");
        assert!(error.to_string().contains("outside the folder"), "{error}");
        assert!(!root.join("ext-evil").exists());
        assert!(!root.join("pwned.txt").exists());
    }
);
source_test!(
    an_ordinary_extension_still_unpacks,
    "tests/test_archive_safety.py::test_an_ordinary_extension_still_unpacks",
    {
        let temp = temp();
        let root = temp.path();
        let dest = root.join("ext");
        fs::create_dir(&dest).expect("extension folder");
        let zip = root.join("e.zip");
        archive(
            &zip,
            None,
            &[
                ("manifest.json", br#"{"name":"x","version":"1"}"#),
                ("js/content.js", b"console.log(1)"),
            ],
        );
        let result = numera_core::storage::extension_package::unpack(
            &fs::read(&zip).expect("zip bytes"),
            &dest,
            false,
        );
        result.expect("ordinary unpack");
        assert!(dest.join("manifest.json").is_file());
        assert!(dest.join("js/content.js").is_file());
    }
);
source_test!(
    an_icon_path_cannot_point_at_a_sibling_directory,
    "tests/test_archive_safety.py::test_an_icon_path_cannot_point_at_a_sibling_directory",
    {
        let temp = temp();
        let root = temp.path();
        let folder = root.join("ext");
        fs::create_dir_all(folder.join("js")).expect("extension");
        let evil = root.join("ext-evil");
        fs::create_dir(&evil).expect("sibling");
        fs::write(evil.join("secret.png"), b"x").expect("secret");
        fs::write(
            folder.join("manifest.json"),
            br#"{"name":"x","version":"1","icons":{"128":"../ext-evil/secret.png"}}"#,
        )
        .expect("manifest");
        assert!(
            numera_core::storage::extensions::describe(&folder)
                .expect("describe")
                .icon
                .is_none()
        );
    }
);
source_test!(
    a_windows_device_name_is_not_a_usable_profile_id_case_012,
    "tests/test_archive_safety.py::test_a_windows_device_name_is_not_a_usable_profile_id[CON]",
    {
        let error = paths::safe_id("CON").expect_err("reserved portable device ID");
        assert!(error.to_string().contains("reserved device name"));
    }
);
source_test!(
    a_windows_device_name_is_not_a_usable_profile_id_case_013,
    "tests/test_archive_safety.py::test_a_windows_device_name_is_not_a_usable_profile_id[PRN]",
    {
        let error = paths::safe_id("PRN").expect_err("reserved portable device ID");
        assert!(error.to_string().contains("reserved device name"));
    }
);
source_test!(
    a_windows_device_name_is_not_a_usable_profile_id_case_014,
    "tests/test_archive_safety.py::test_a_windows_device_name_is_not_a_usable_profile_id[AUX]",
    {
        let error = paths::safe_id("AUX").expect_err("reserved portable device ID");
        assert!(error.to_string().contains("reserved device name"));
    }
);
source_test!(
    a_windows_device_name_is_not_a_usable_profile_id_case_015,
    "tests/test_archive_safety.py::test_a_windows_device_name_is_not_a_usable_profile_id[NUL]",
    {
        let error = paths::safe_id("NUL").expect_err("reserved portable device ID");
        assert!(error.to_string().contains("reserved device name"));
    }
);
source_test!(
    a_windows_device_name_is_not_a_usable_profile_id_case_016,
    "tests/test_archive_safety.py::test_a_windows_device_name_is_not_a_usable_profile_id[COM1]",
    {
        let error = paths::safe_id("COM1").expect_err("reserved portable device ID");
        assert!(error.to_string().contains("reserved device name"));
    }
);
source_test!(
    a_windows_device_name_is_not_a_usable_profile_id_case_017,
    "tests/test_archive_safety.py::test_a_windows_device_name_is_not_a_usable_profile_id[COM9]",
    {
        let error = paths::safe_id("COM9").expect_err("reserved portable device ID");
        assert!(error.to_string().contains("reserved device name"));
    }
);
source_test!(
    a_windows_device_name_is_not_a_usable_profile_id_case_018,
    "tests/test_archive_safety.py::test_a_windows_device_name_is_not_a_usable_profile_id[LPT1]",
    {
        let error = paths::safe_id("LPT1").expect_err("reserved portable device ID");
        assert!(error.to_string().contains("reserved device name"));
    }
);
source_test!(
    a_windows_device_name_is_not_a_usable_profile_id_case_019,
    "tests/test_archive_safety.py::test_a_windows_device_name_is_not_a_usable_profile_id[LPT9]",
    {
        let error = paths::safe_id("LPT9").expect_err("reserved portable device ID");
        assert!(error.to_string().contains("reserved device name"));
    }
);
source_test!(
    a_windows_device_name_is_not_a_usable_profile_id_case_020,
    "tests/test_archive_safety.py::test_a_windows_device_name_is_not_a_usable_profile_id[con]",
    {
        let error = paths::safe_id("con").expect_err("reserved portable device ID");
        assert!(error.to_string().contains("reserved device name"));
    }
);
source_test!(
    a_windows_device_name_is_not_a_usable_profile_id_case_021,
    "tests/test_archive_safety.py::test_a_windows_device_name_is_not_a_usable_profile_id[NuL]",
    {
        let error = paths::safe_id("NuL").expect_err("reserved portable device ID");
        assert!(error.to_string().contains("reserved device name"));
    }
);
source_test!(
    a_device_name_with_an_extension_is_refused_too_case_022,
    "tests/test_archive_safety.py::test_a_device_name_with_an_extension_is_refused_too[nul.json]",
    {
        assert!(paths::safe_id("nul.json").is_err());
    }
);
source_test!(
    a_device_name_with_an_extension_is_refused_too_case_023,
    "tests/test_archive_safety.py::test_a_device_name_with_an_extension_is_refused_too[COM1.backup]",
    {
        assert!(paths::safe_id("COM1.backup").is_err());
    }
);
source_test!(
    a_device_name_with_an_extension_is_refused_too_case_024,
    "tests/test_archive_safety.py::test_a_device_name_with_an_extension_is_refused_too[aux.tar.gz]",
    {
        assert!(paths::safe_id("aux.tar.gz").is_err());
    }
);
source_test!(
    a_device_name_with_an_extension_is_refused_too_case_025,
    "tests/test_archive_safety.py::test_a_device_name_with_an_extension_is_refused_too[CON.txt]",
    {
        assert!(paths::safe_id("CON.txt").is_err());
    }
);
source_test!(
    names_that_merely_look_like_devices_are_fine_case_026,
    "tests/test_archive_safety.py::test_names_that_merely_look_like_devices_are_fine[CONS]",
    {
        assert_eq!(paths::safe_id("CONS").expect("legal ID"), "CONS");
    }
);
source_test!(
    names_that_merely_look_like_devices_are_fine_case_027,
    "tests/test_archive_safety.py::test_names_that_merely_look_like_devices_are_fine[console]",
    {
        assert_eq!(paths::safe_id("console").expect("legal ID"), "console");
    }
);
source_test!(
    names_that_merely_look_like_devices_are_fine_case_028,
    "tests/test_archive_safety.py::test_names_that_merely_look_like_devices_are_fine[COM]",
    {
        assert_eq!(paths::safe_id("COM").expect("legal ID"), "COM");
    }
);
source_test!(
    names_that_merely_look_like_devices_are_fine_case_029,
    "tests/test_archive_safety.py::test_names_that_merely_look_like_devices_are_fine[COM10]",
    {
        assert_eq!(paths::safe_id("COM10").expect("legal ID"), "COM10");
    }
);
source_test!(
    names_that_merely_look_like_devices_are_fine_case_030,
    "tests/test_archive_safety.py::test_names_that_merely_look_like_devices_are_fine[LPT10]",
    {
        assert_eq!(paths::safe_id("LPT10").expect("legal ID"), "LPT10");
    }
);
source_test!(
    names_that_merely_look_like_devices_are_fine_case_031,
    "tests/test_archive_safety.py::test_names_that_merely_look_like_devices_are_fine[NULL]",
    {
        assert_eq!(paths::safe_id("NULL").expect("legal ID"), "NULL");
    }
);
source_test!(
    names_that_merely_look_like_devices_are_fine_case_032,
    "tests/test_archive_safety.py::test_names_that_merely_look_like_devices_are_fine[auxiliary]",
    {
        assert_eq!(paths::safe_id("auxiliary").expect("legal ID"), "auxiliary");
    }
);
source_test!(
    names_that_merely_look_like_devices_are_fine_case_033,
    "tests/test_archive_safety.py::test_names_that_merely_look_like_devices_are_fine[ab12cd34ef56]",
    {
        assert_eq!(
            paths::safe_id("ab12cd34ef56").expect("legal ID"),
            "ab12cd34ef56"
        );
    }
);
source_test!(
    names_that_merely_look_like_devices_are_fine_case_034,
    "tests/test_archive_safety.py::test_names_that_merely_look_like_devices_are_fine[a-b_c]",
    {
        assert_eq!(paths::safe_id("a-b_c").expect("legal ID"), "a-b_c");
    }
);
source_test!(
    profile_id_requires_a_complete_portable_filename_case_035,
    "tests/test_archive_safety.py::test_profile_id_requires_a_complete_portable_filename[valid\\n]",
    {
        assert!(paths::safe_id("valid\n").is_err());
    }
);
source_test!(
    profile_id_requires_a_complete_portable_filename_case_036,
    "tests/test_archive_safety.py::test_profile_id_requires_a_complete_portable_filename[valid\\r\\n]",
    {
        assert!(paths::safe_id("valid\r\n").is_err());
    }
);
source_test!(
    profile_id_requires_a_complete_portable_filename_case_037,
    "tests/test_archive_safety.py::test_profile_id_requires_a_complete_portable_filename[../escape]",
    {
        assert!(paths::safe_id("../escape").is_err());
    }
);
source_test!(
    profile_id_requires_a_complete_portable_filename_case_038,
    "tests/test_archive_safety.py::test_profile_id_requires_a_complete_portable_filename[a/b]",
    {
        assert!(paths::safe_id("a/b").is_err());
    }
);
source_test!(
    profile_id_requires_a_complete_portable_filename_case_039,
    "tests/test_archive_safety.py::test_profile_id_requires_a_complete_portable_filename[a\\\\b]",
    {
        assert!(paths::safe_id("a\\b").is_err());
    }
);

#[path = "archive_safety/ownership_and_paths.rs"]
mod ownership_and_paths;
