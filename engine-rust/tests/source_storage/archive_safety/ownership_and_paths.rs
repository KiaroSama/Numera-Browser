use super::*;

source_test!(
    json_replacement_never_overwrites_an_unowned_temporary_file,
    "tests/test_archive_safety.py::test_json_replacement_never_overwrites_an_unowned_temporary_file",
    {
        let temp = temp();
        let root = temp.path();
        let target = root.join("profile.json");
        let sentinel = root.join("unrelated.json");
        fs::write(&sentinel, b"preserve").expect("sentinel");
        let collision = Arc::new(Mutex::new(None));
        let observed = collision.clone();
        let error = testing::with_observer(
            move |event| {
                if event.operation == "before-temporary-create" {
                    fs::write(&event.path, b"preexisting owner")?;
                    *observed.lock().expect("observed") = Some(event.path.clone());
                }
                Ok(Action::Continue)
            },
            || write_json(&target, &json!({"name":"fixture"})),
        )
        .expect_err("create_new collision");
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(fs::read(sentinel).expect("sentinel"), b"preserve");
        assert!(!target.exists());
        assert_eq!(
            fs::read(
                collision
                    .lock()
                    .expect("collision")
                    .as_ref()
                    .expect("temporary")
            )
            .expect("existing temporary"),
            b"preexisting owner"
        );
    }
);
source_test!(
    profile_path_never_resolves_one_id_into_another,
    "tests/test_archive_safety.py::test_profile_path_never_resolves_one_id_into_another",
    {
        let temp = temp();
        let root = temp.path();
        let target = root.join("first.json");
        let other = root.join("second.json");
        fs::write(&other, b"preserve").expect("other owner");
        let error = testing::with_path_resolver(
            move |path| Ok((path == target).then(|| other.clone())),
            || paths::id_path(root, "first", ".json"),
        )
        .expect_err("linked ID");
        assert!(error.to_string().contains("linked"));
        assert_eq!(
            fs::read(root.join("second.json")).expect("other owner"),
            b"preserve"
        );
        // An actual same-file spelling alias is valid on a case-insensitive
        // host. A hard link supplies that same identity control on Linux.
        let stored = root.join("fixture.json");
        let alias = root.join("Fixture.json");
        fs::write(&stored, b"same owned file").expect("stored spelling");
        if !alias.exists() {
            fs::hard_link(&stored, &alias).expect("same-file alias");
        }
        let expected = alias.clone();
        testing::with_path_resolver(
            move |path| Ok((path == alias).then(|| stored.clone())),
            || {
                assert_eq!(
                    paths::id_path(root, "Fixture", ".json").expect("same file"),
                    expected
                )
            },
        );
    }
);
source_test!(
    a_linked_session_claim_stays_owned_instead_of_appearing_absent,
    "tests/test_archive_safety.py::test_a_linked_session_claim_stays_owned_instead_of_appearing_absent",
    {
        let temp = temp();
        let root = temp.path();
        use numera_core::ownership::claims::{self, Claim, State};
        let directory = root.join("sessions");
        fs::create_dir(&directory).expect("sessions");
        let claim = directory.join("fixture.json");
        fs::write(&claim, b"preserve uncertain owner").expect("claim");
        let other = directory.join("other.json");
        testing::with_path_resolver(
            move |path| Ok((path == claim).then(|| other.clone())),
            || {
                let claim = claims::read(root, "fixture");
                assert!(matches!(claim, Claim::Unreadable));
                assert_eq!(claims::state(&claim, "host"), State::Unknown);
                assert_eq!(
                    claims::refuse_if_busy(root, "fixture", "host")
                        .expect_err("busy")
                        .kind(),
                    io::ErrorKind::WouldBlock
                );
                assert!(matches!(claims::read(root, "../escape"), Claim::Absent));
            },
        );
        assert_eq!(
            fs::read(directory.join("fixture.json")).expect("uncertain claim"),
            b"preserve uncertain owner"
        );
    }
);
source_test!(
    archive_path_is_refused_before_probing_an_outside_target_case_043,
    "tests/test_archive_safety.py::test_archive_path_is_refused_before_probing_an_outside_target[../outside]",
    {
        let temp = temp();
        let root = temp.path();
        let records = root.join("records");
        fs::create_dir(&records).expect("records");
        let error = testing::with_path_resolver(
            |path| {
                panic!(
                    "escaping member reached physical resolution: {}",
                    path.display()
                )
            },
            || archive_paths::member_path(&records, "../outside"),
        )
        .expect_err("lexical escape");
        assert!(error.to_string().contains("escapes"));
    }
);
source_test!(
    archive_path_is_refused_before_probing_an_outside_target_case_044,
    "tests/test_archive_safety.py::test_archive_path_is_refused_before_probing_an_outside_target[../records-evil/file]",
    {
        let temp = temp();
        let root = temp.path();
        let records = root.join("records");
        fs::create_dir(&records).expect("records");
        let error = testing::with_path_resolver(
            |path| {
                panic!(
                    "escaping member reached physical resolution: {}",
                    path.display()
                )
            },
            || archive_paths::member_path(&records, "../records-evil/file"),
        )
        .expect_err("lexical escape");
        assert!(error.to_string().contains("escapes"));
    }
);
source_test!(
    archive_path_is_refused_before_probing_an_outside_target_case_045,
    "tests/test_archive_safety.py::test_archive_path_is_refused_before_probing_an_outside_target[child/../../outside]",
    {
        let temp = temp();
        let root = temp.path();
        let records = root.join("records");
        fs::create_dir(&records).expect("records");
        let error = testing::with_path_resolver(
            |path| {
                panic!(
                    "escaping member reached physical resolution: {}",
                    path.display()
                )
            },
            || archive_paths::member_path(&records, "child/../../outside"),
        )
        .expect_err("lexical escape");
        assert!(error.to_string().contains("escapes"));
    }
);
source_test!(
    physical_check_keeps_links_before_parent_components_case_046,
    "tests/test_archive_safety.py::test_physical_check_keeps_links_before_parent_components[archive]",
    {
        let temp = temp();
        let root = temp.path();
        let records = root.join("records");
        fs::create_dir(&records).expect("records");
        let member = records.join("linked/../target");
        let outside = root.join("outside/target");
        let hits = Arc::new(Mutex::new(0));
        let seen = hits.clone();
        let error = testing::with_path_resolver(
            move |path| {
                if path == member {
                    *seen.lock().expect("hits") += 1;
                    Ok(Some(outside.clone()))
                } else {
                    Ok(None)
                }
            },
            || archive_paths::member_path(&records, "linked/../target").map_err(io::Error::other),
        )
        .expect_err("physical escape");
        assert!(error.to_string().contains("escapes"));
        assert_eq!(
            *hits.lock().expect("hits"),
            1,
            "physical resolution retained link before parent"
        );
    }
);
source_test!(
    physical_check_keeps_links_before_parent_components_case_047,
    "tests/test_archive_safety.py::test_physical_check_keeps_links_before_parent_components[profile]",
    {
        let temp = temp();
        let root = temp.path();
        let records = root.join("records");
        fs::create_dir(&records).expect("records");
        let member = records.join("linked/../target");
        let outside = root.join("outside/target");
        let hits = Arc::new(Mutex::new(0));
        let seen = hits.clone();
        let error = testing::with_path_resolver(
            move |path| {
                if path == member {
                    *seen.lock().expect("hits") += 1;
                    Ok(Some(outside.clone()))
                } else {
                    Ok(None)
                }
            },
            || paths::id_path(&records, "linked", "/../target").map_err(io::Error::other),
        )
        .expect_err("physical escape");
        assert!(error.to_string().contains("escapes"));
        assert_eq!(
            *hits.lock().expect("hits"),
            1,
            "physical resolution retained link before parent"
        );
    }
);
source_test!(
    physical_sibling_is_refused_before_accessing_the_resolved_target,
    "tests/test_archive_safety.py::test_physical_sibling_is_refused_before_accessing_the_resolved_target",
    {
        let temp = temp();
        let root = temp.path();
        let records = root.join("records");
        fs::create_dir(&records).expect("records");
        let member = records.join("linked");
        let outside = root.join("records-evil/target");
        let forbidden = outside.clone();
        let error = testing::with_path_resolver(
            move |path| Ok((path == member).then(|| outside.clone())),
            || {
                testing::with_observer(
                    move |event| {
                        if event.operation == "before-path-final-probe" {
                            assert_ne!(
                                event.path, forbidden,
                                "outside target reached final filesystem resolution"
                            );
                        }
                        Ok(Action::Continue)
                    },
                    || archive_paths::member_path(&records, "linked"),
                )
            },
        )
        .expect_err("physical sibling escape");
        assert!(error.to_string().contains("escapes"));
    }
);
source_test!(
    profile_path_rejects_an_escaping_suffix_before_filesystem_access,
    "tests/test_archive_safety.py::test_profile_path_rejects_an_escaping_suffix_before_filesystem_access",
    {
        let temp = temp();
        let root = temp.path();
        let error = testing::with_observer(
            |event| {
                assert_ne!(
                    event.operation, "before-path-probe",
                    "escaping suffix reached filesystem probe"
                );
                Ok(Action::Continue)
            },
            || paths::id_path(root, "fixture", "/../../outside"),
        )
        .expect_err("suffix escape");
        assert!(error.to_string().contains("escapes"));
    }
);
source_test!(
    json_replacement_uses_private_file_permissions_on_posix,
    "tests/test_archive_safety.py::test_json_replacement_uses_private_file_permissions_on_posix",
    {
        let temp = temp();
        let root = temp.path();
        let target = root.join("credentials.json");
        write_json(&target, &json!({"fixture":"synthetic"})).expect("private write");
        assert_eq!(
            serde_json::from_slice::<Value>(&fs::read(&target).expect("bytes")).expect("JSON"),
            json!({"fixture":"synthetic"})
        );
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(
                fs::metadata(&target)
                    .expect("metadata")
                    .permissions()
                    .mode()
                    & 0o777,
                0o600
            );
        }
    }
);
