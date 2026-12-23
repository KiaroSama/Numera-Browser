use super::*;
#[path = "cleanup/helpers.rs"]
mod helpers;
source_test!(
    test_public_run_reports_failed_cleanup_without_swallowing_or_repeating_5_unlink_3ed4e6,
    "tests/test_migration_cleanup.py::test_public_run_reports_failed_cleanup_without_swallowing_or_repeating[5-unlink]",
    { helpers::assert_failed_cleanup("unlink", Some(5), "unlink", "5") }
);
source_test!(
    test_public_run_reports_failed_cleanup_without_swallowing_or_repeating_5_rmdir_58af57,
    "tests/test_migration_cleanup.py::test_public_run_reports_failed_cleanup_without_swallowing_or_repeating[5-rmdir]",
    { helpers::assert_failed_cleanup("rmdir", Some(5), "rmdir", "5") }
);
source_test!(
    test_public_run_reports_failed_cleanup_without_swallowing_or_repeating_5_scandir_c1f058,
    "tests/test_migration_cleanup.py::test_public_run_reports_failed_cleanup_without_swallowing_or_repeating[5-scandir]",
    { helpers::assert_failed_cleanup("scandir", Some(5), "scandir", "5") }
);
source_test!(
    test_public_run_reports_failed_cleanup_without_swallowing_or_repeating_5_islink_b17cb4,
    "tests/test_migration_cleanup.py::test_public_run_reports_failed_cleanup_without_swallowing_or_repeating[5-islink]",
    { helpers::assert_failed_cleanup("islink", Some(5), "islink", "5") }
);
source_test!(
    test_public_run_reports_failed_cleanup_without_swallowing_or_repeating_5_unknown_3d80ea,
    "tests/test_migration_cleanup.py::test_public_run_reports_failed_cleanup_without_swallowing_or_repeating[5-unknown]",
    { helpers::assert_failed_cleanup("unknown\nprivate-operation", Some(5), "unknown", "5") }
);
source_test!(
    test_public_run_reports_failed_cleanup_without_swallowing_or_repeating_32_unlink_17e5b1,
    "tests/test_migration_cleanup.py::test_public_run_reports_failed_cleanup_without_swallowing_or_repeating[32-unlink]",
    { helpers::assert_failed_cleanup("unlink", Some(32), "unlink", "32") }
);
source_test!(
    test_public_run_reports_failed_cleanup_without_swallowing_or_repeating_32_rmdir_038ce3,
    "tests/test_migration_cleanup.py::test_public_run_reports_failed_cleanup_without_swallowing_or_repeating[32-rmdir]",
    { helpers::assert_failed_cleanup("rmdir", Some(32), "rmdir", "32") }
);
source_test!(
    test_public_run_reports_failed_cleanup_without_swallowing_or_repeating_32_scandir_571943,
    "tests/test_migration_cleanup.py::test_public_run_reports_failed_cleanup_without_swallowing_or_repeating[32-scandir]",
    { helpers::assert_failed_cleanup("scandir", Some(32), "scandir", "32") }
);
source_test!(
    test_public_run_reports_failed_cleanup_without_swallowing_or_repeating_32_islink_398716,
    "tests/test_migration_cleanup.py::test_public_run_reports_failed_cleanup_without_swallowing_or_repeating[32-islink]",
    { helpers::assert_failed_cleanup("islink", Some(32), "islink", "32") }
);
source_test!(
    test_public_run_reports_failed_cleanup_without_swallowing_or_repeating_32_unknown_b2aae6,
    "tests/test_migration_cleanup.py::test_public_run_reports_failed_cleanup_without_swallowing_or_repeating[32-unknown]",
    { helpers::assert_failed_cleanup("unknown\nprivate-operation", Some(32), "unknown", "32") }
);
source_test!(
    test_public_run_reports_failed_cleanup_without_swallowing_or_repeating_none_unlink_53d3d0,
    "tests/test_migration_cleanup.py::test_public_run_reports_failed_cleanup_without_swallowing_or_repeating[None-unlink]",
    { helpers::assert_failed_cleanup("unlink", None, "unlink", "None") }
);
source_test!(
    test_public_run_reports_failed_cleanup_without_swallowing_or_repeating_none_rmdir_ee223c,
    "tests/test_migration_cleanup.py::test_public_run_reports_failed_cleanup_without_swallowing_or_repeating[None-rmdir]",
    { helpers::assert_failed_cleanup("rmdir", None, "rmdir", "None") }
);
source_test!(
    test_public_run_reports_failed_cleanup_without_swallowing_or_repeating_none_scandir_f31948,
    "tests/test_migration_cleanup.py::test_public_run_reports_failed_cleanup_without_swallowing_or_repeating[None-scandir]",
    { helpers::assert_failed_cleanup("scandir", None, "scandir", "None") }
);
source_test!(
    test_public_run_reports_failed_cleanup_without_swallowing_or_repeating_none_islink_ca5a31,
    "tests/test_migration_cleanup.py::test_public_run_reports_failed_cleanup_without_swallowing_or_repeating[None-islink]",
    { helpers::assert_failed_cleanup("islink", None, "islink", "None") }
);
source_test!(
    test_public_run_reports_failed_cleanup_without_swallowing_or_repeating_none_unknown_85f81b,
    "tests/test_migration_cleanup.py::test_public_run_reports_failed_cleanup_without_swallowing_or_repeating[None-unknown]",
    { helpers::assert_failed_cleanup("unknown\nprivate-operation", None, "unknown", "None") }
);
source_test!(
    test_timeout_trigger_is_retained_before_fatal_cleanup_settled_wall_bfa81b,
    "tests/test_migration_cleanup.py::test_timeout_trigger_is_retained_before_fatal_cleanup[settled-wall]",
    { helpers::assert_timeout_trigger("settled", false, 5, 10, "true", "false") }
);
source_test!(
    test_timeout_trigger_is_retained_before_fatal_cleanup_settled_idle_50c17c,
    "tests/test_migration_cleanup.py::test_timeout_trigger_is_retained_before_fatal_cleanup[settled-idle]",
    { helpers::assert_timeout_trigger("settled", false, 10, 5, "false", "true") }
);
source_test!(
    test_timeout_trigger_is_retained_before_fatal_cleanup_settled_both_dac14a,
    "tests/test_migration_cleanup.py::test_timeout_trigger_is_retained_before_fatal_cleanup[settled-both]",
    { helpers::assert_timeout_trigger("settled", false, 5, 5, "true", "true") }
);
source_test!(
    test_timeout_trigger_is_retained_before_fatal_cleanup_reader_unsettled_wall_bda9cd,
    "tests/test_migration_cleanup.py::test_timeout_trigger_is_retained_before_fatal_cleanup[reader-unsettled-wall]",
    { helpers::assert_timeout_trigger("unsettled", true, 5, 10, "true", "false") }
);
source_test!(
    test_timeout_trigger_is_retained_before_fatal_cleanup_reader_unsettled_idle_cb6509,
    "tests/test_migration_cleanup.py::test_timeout_trigger_is_retained_before_fatal_cleanup[reader-unsettled-idle]",
    { helpers::assert_timeout_trigger("unsettled", true, 10, 5, "false", "true") }
);
source_test!(
    test_timeout_trigger_is_retained_before_fatal_cleanup_reader_unsettled_both_885256,
    "tests/test_migration_cleanup.py::test_timeout_trigger_is_retained_before_fatal_cleanup[reader-unsettled-both]",
    { helpers::assert_timeout_trigger("unsettled", true, 5, 5, "true", "true") }
);
source_test!(
    test_cleanup_diagnostic_is_load_bearing_against_exact_previous_runner,
    "tests/test_migration_cleanup.py::test_cleanup_diagnostic_is_load_bearing_against_exact_previous_runner",
    {
        let t = Temp::new()?;
        let owned = t.path().join("historical-native-control");
        let fixture = Fixture::create(&owned)?;
        let retained = owned.join("payload");
        fs::write(&retained, b"retained fixture bytes")?;
        let run = |messages: &mut Vec<String>| -> io::Result<()> {
            remove_owned_with(
                fixture.path(),
                |event, path| {
                    if event == CleanupOperation::Islink && path == retained {
                        return Err(CleanupFault {
                            operation: CleanupOperation::Unlink,
                            error: io::Error::from_raw_os_error(13),
                            winerror: Some(32),
                        });
                    }
                    Ok(())
                },
                |diagnostic| messages.push(diagnostic.to_string()),
            )
        };
        let mut current = Vec::new();
        assert!(run(&mut current).is_err());
        assert_eq!(current.len(), 1);
        assert!(current[0].contains("Owned temp cleanup failed operation=unlink"));
        // The frozen previous runner's defect was a propagated filesystem error with
        // no cleanup diagnostic. Its native counterexample uses the exact same real
        // filesystem failure, discarding only the emitted diagnostic.
        let mut historical = Vec::<String>::new();
        let result = remove_owned_with(
            fixture.path(),
            |event, path| {
                if event == CleanupOperation::Islink && path == retained {
                    return Err(CleanupFault {
                        operation: CleanupOperation::Unlink,
                        error: io::Error::from_raw_os_error(13),
                        winerror: Some(32),
                    });
                }
                Ok(())
            },
            |_| {},
        );
        assert!(result.is_err());
        let detected = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            assert_eq!(
                historical.len(),
                1,
                "Owned cleanup failure diagnostic missing"
            );
        }));
        assert!(detected.is_err());
        historical.clear();
        assert_eq!(fs::read(retained)?, b"retained fixture bytes");

        Ok(())
    }
);
