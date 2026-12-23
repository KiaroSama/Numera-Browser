use super::*;

source_test!(
    test_missing_selected_binary_refuses_before_vendor_import_absent,
    "tests/test_adapter_acquisition.py::test_missing_selected_binary_refuses_before_vendor_import[absent]",
    {
        missing("absent");
    }
);
source_test!(
    test_missing_selected_binary_refuses_before_vendor_import_empty,
    "tests/test_adapter_acquisition.py::test_missing_selected_binary_refuses_before_vendor_import[empty]",
    {
        missing("empty");
    }
);
source_test!(
    test_missing_selected_binary_refuses_before_vendor_import_missing,
    "tests/test_adapter_acquisition.py::test_missing_selected_binary_refuses_before_vendor_import[missing]",
    {
        missing("missing");
    }
);
source_test!(
    test_missing_selected_binary_refuses_before_vendor_import_directory,
    "tests/test_adapter_acquisition.py::test_missing_selected_binary_refuses_before_vendor_import[directory]",
    {
        missing("directory");
    }
);
source_test!(
    test_existing_native_selection_disables_updates_before_import_and_preserves_sdk_options,
    "tests/test_adapter_acquisition.py::test_existing_native_selection_disables_updates_before_import_and_preserves_sdk_options",
    {
        let d = fresh();
        let binary = d.path().join("selected-browser");
        fs::write(&binary, b"selected executable").expect("browser contract");
        let before = fs::read(&binary).expect("browser contract");
        let mut w = Worker::new(
            d.path(),
            "normal",
            Some(binary.to_str().expect("browser contract")),
            None,
        );
        w.hello();
        let options = json!({"user_data_dir":d.path().join("profile"),"headless":true,"browser_version":"146.0.7680.177.5"});
        assert_eq!(w.call(json!({"id":2,"protocol":1,"operation":"open","backend":"cloak","options":options,"init_scripts":[]}),0)["ok"],true);
        assert_eq!(
            w.call(json!({"id":3,"protocol":1,"operation":"close"}), 0)["ok"],
            true
        );
        w.finish();
        let policy: Value = serde_json::from_slice(
            &fs::read(d.path().join("driver/driver-policy.json"))
                .expect("vendor policy observation"),
        )
        .expect("vendor policy JSON");
        assert_eq!(
            policy["auto_update"], "false",
            "updates disabled before vendor process entry"
        );
        let req = support::requests(&d.path().join("driver"));
        let launch = req
            .iter()
            .find(|r| r["method"] == "launchPersistentContext")
            .expect("browser contract");
        assert_eq!(launch["params"]["executablePath"], json!(binary));
        assert_eq!(launch["params"]["headless"], true);
        assert_eq!(fs::read(binary).expect("browser contract"), before);
        assert_eq!(options["browser_version"], "146.0.7680.177.5");
    }
);
source_test!(
    test_sdk_operation_timing_never_logs_payloads_false_false_0_none,
    "tests/test_adapter_acquisition.py::test_sdk_operation_timing_never_logs_payloads[False-False-0-None]",
    {
        timing(false, false, 0, None);
    }
);
source_test!(
    test_sdk_operation_timing_never_logs_payloads_false_true_0_none,
    "tests/test_adapter_acquisition.py::test_sdk_operation_timing_never_logs_payloads[False-True-0-None]",
    {
        timing(false, true, 0, None);
    }
);
source_test!(
    test_sdk_operation_timing_never_logs_payloads_true_false_0_none,
    "tests/test_adapter_acquisition.py::test_sdk_operation_timing_never_logs_payloads[True-False-0-None]",
    {
        timing(true, false, 0, None);
    }
);
source_test!(
    test_sdk_operation_timing_never_logs_payloads_false_false_0_poll,
    "tests/test_adapter_acquisition.py::test_sdk_operation_timing_never_logs_payloads[False-False-0-poll]",
    {
        timing(false, false, 0, Some("poll"));
    }
);
source_test!(
    test_sdk_operation_timing_never_logs_payloads_false_true_0_pump,
    "tests/test_adapter_acquisition.py::test_sdk_operation_timing_never_logs_payloads[False-True-0-pump]",
    {
        timing(false, true, 0, Some("pump"));
    }
);
source_test!(
    test_sdk_operation_timing_never_logs_payloads_false_false_7_none,
    "tests/test_adapter_acquisition.py::test_sdk_operation_timing_never_logs_payloads[False-False-7-None]",
    {
        timing(false, false, 7, None);
    }
);
source_test!(
    test_sdk_operation_timing_never_logs_payloads_true_false_7_none,
    "tests/test_adapter_acquisition.py::test_sdk_operation_timing_never_logs_payloads[True-False-7-None]",
    {
        timing(true, false, 7, None);
    }
);
source_test!(
    test_sdk_operation_timing_never_logs_payloads_false_false_7_fragment_wait,
    "tests/test_adapter_acquisition.py::test_sdk_operation_timing_never_logs_payloads[False-False-7-fragment-wait]",
    {
        timing(false, false, 7, Some("fragment-wait"));
    }
);
source_test!(
    test_frame_input_preserves_readiness_framing_and_eof_ready,
    "tests/test_adapter_acquisition.py::test_frame_input_preserves_readiness_framing_and_eof[ready]",
    {
        framing("ready");
    }
);
source_test!(
    test_frame_input_preserves_readiness_framing_and_eof_idle,
    "tests/test_adapter_acquisition.py::test_frame_input_preserves_readiness_framing_and_eof[idle]",
    {
        framing("idle");
    }
);
source_test!(
    test_frame_input_preserves_readiness_framing_and_eof_buffered,
    "tests/test_adapter_acquisition.py::test_frame_input_preserves_readiness_framing_and_eof[buffered]",
    {
        framing("buffered");
    }
);
source_test!(
    test_frame_input_preserves_readiness_framing_and_eof_partial,
    "tests/test_adapter_acquisition.py::test_frame_input_preserves_readiness_framing_and_eof[partial]",
    {
        framing("partial");
    }
);
source_test!(
    test_frame_input_preserves_readiness_framing_and_eof_eof,
    "tests/test_adapter_acquisition.py::test_frame_input_preserves_readiness_framing_and_eof[eof]",
    {
        framing("eof");
    }
);
source_test!(
    test_frame_input_preserves_readiness_framing_and_eof_partial_eof,
    "tests/test_adapter_acquisition.py::test_frame_input_preserves_readiness_framing_and_eof[partial-eof]",
    {
        framing("partial-eof");
    }
);
source_test!(
    test_frame_input_preserves_readiness_framing_and_eof_oversized,
    "tests/test_adapter_acquisition.py::test_frame_input_preserves_readiness_framing_and_eof[oversized]",
    {
        framing("oversized");
    }
);
source_test!(
    test_frame_input_preserves_readiness_framing_and_eof_invalid_json,
    "tests/test_adapter_acquisition.py::test_frame_input_preserves_readiness_framing_and_eof[invalid-json]",
    {
        framing("invalid-json");
    }
);
source_test!(
    test_frame_input_preserves_readiness_framing_and_eof_nonobject,
    "tests/test_adapter_acquisition.py::test_frame_input_preserves_readiness_framing_and_eof[nonobject]",
    {
        framing("nonobject");
    }
);
source_test!(
    test_frame_input_preserves_readiness_framing_and_eof_read_error,
    "tests/test_adapter_acquisition.py::test_frame_input_preserves_readiness_framing_and_eof[read-error]",
    {
        framing("read-error");
    }
);
source_test!(
    test_frame_input_preserves_readiness_framing_and_eof_would_block,
    "tests/test_adapter_acquisition.py::test_frame_input_preserves_readiness_framing_and_eof[would-block]",
    {
        framing("would-block");
    }
);
source_test!(
    test_windows_frame_wait_stops_on_readiness_or_its_deadline_ready,
    "tests/test_adapter_acquisition.py::test_windows_frame_wait_stops_on_readiness_or_its_deadline[ready]",
    {
        pipe("ready");
        #[cfg(unix)]
        uncertain_birth_during_settlement();
    }
);
source_test!(
    test_windows_frame_wait_stops_on_readiness_or_its_deadline_arrival,
    "tests/test_adapter_acquisition.py::test_windows_frame_wait_stops_on_readiness_or_its_deadline[arrival]",
    {
        pipe("arrival");
    }
);
source_test!(
    test_windows_frame_wait_stops_on_readiness_or_its_deadline_idle,
    "tests/test_adapter_acquisition.py::test_windows_frame_wait_stops_on_readiness_or_its_deadline[idle]",
    {
        pipe("idle");
    }
);
source_test!(
    test_windows_frame_wait_stops_on_readiness_or_its_deadline_eof,
    "tests/test_adapter_acquisition.py::test_windows_frame_wait_stops_on_readiness_or_its_deadline[eof]",
    {
        pipe("eof");
    }
);
source_test!(
    test_windows_frame_wait_stops_on_readiness_or_its_deadline_error,
    "tests/test_adapter_acquisition.py::test_windows_frame_wait_stops_on_readiness_or_its_deadline[error]",
    {
        pipe("error");
    }
);
source_test!(
    test_frame_input_rejects_invalid_wait_before_pipe_access_1,
    "tests/test_adapter_acquisition.py::test_frame_input_rejects_invalid_wait_before_pipe_access[-1]",
    {
        invalid_wait(-1.0);
    }
);
source_test!(
    test_frame_input_rejects_invalid_wait_before_pipe_access_0_026,
    "tests/test_adapter_acquisition.py::test_frame_input_rejects_invalid_wait_before_pipe_access[0.026]",
    {
        invalid_wait(0.026);
    }
);
source_test!(
    test_frame_input_rejects_invalid_wait_before_pipe_access_inf,
    "tests/test_adapter_acquisition.py::test_frame_input_rejects_invalid_wait_before_pipe_access[inf]",
    {
        invalid_wait(f64::INFINITY);
    }
);
source_test!(
    test_frame_input_rejects_invalid_wait_before_pipe_access_nan,
    "tests/test_adapter_acquisition.py::test_frame_input_rejects_invalid_wait_before_pipe_access[nan]",
    {
        invalid_wait(f64::NAN);
    }
);
