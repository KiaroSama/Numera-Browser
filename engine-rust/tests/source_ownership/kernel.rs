use super::*;
#[path = "kernel/lifecycle.rs"]
mod lifecycle;
#[path = "kernel/platform.rs"]
mod platform;
#[path = "kernel/support.rs"]
mod support;

source_test!(
    helper_lifecycle_a_timed_out_helper_is_reaped,
    "tests/test_helper_lifecycle.py::test_a_timed_out_helper_is_reaped",
    { lifecycle::helper_lifecycle_a_timed_out_helper_is_reaped() }
);
source_test!(
    helper_lifecycle_an_unexpected_exception_still_ends_the_helper,
    "tests/test_helper_lifecycle.py::test_an_unexpected_exception_still_ends_the_helper",
    { lifecycle::helper_lifecycle_an_unexpected_exception_still_ends_the_helper() }
);
source_test!(
    helper_ownership_a_reader_that_cannot_reach_the_end_says_so,
    "tests/test_helper_ownership.py::test_a_reader_that_cannot_reach_the_end_says_so",
    { lifecycle::helper_ownership_a_reader_that_cannot_reach_the_end_says_so() }
);
source_test!(
    helper_terminal_state_a_clean_exit_with_failed_cleanup_is_not_a_result,
    "tests/test_helper_terminal_state.py::test_a_clean_exit_with_failed_cleanup_is_not_a_result",
    { lifecycle::helper_terminal_state_a_clean_exit_with_failed_cleanup_is_not_a_result() }
);
source_test!(
    helper_lifecycle_matrix_failed_report_after_a_descendant_exists_ends_the_whole_tree,
    "tests/test_helper_lifecycle_matrix.py::test_failed_report_after_a_descendant_exists_ends_the_whole_tree",
    {
        lifecycle::helper_lifecycle_matrix_failed_report_after_a_descendant_exists_ends_the_whole_tree()
    }
);
source_test!(
    helper_lifecycle_matrix_failed_claim_callback_ends_the_captured_tree,
    "tests/test_helper_lifecycle_matrix.py::test_failed_claim_callback_ends_the_captured_tree",
    { lifecycle::helper_lifecycle_matrix_failed_claim_callback_ends_the_captured_tree() }
);
source_test!(
    session_tree_mandatory_a_claim_that_cannot_be_narrowed_stops_the_driver,
    "tests/test_session_tree_mandatory.py::test_a_claim_that_cannot_be_narrowed_stops_the_driver",
    { lifecycle::session_tree_mandatory_a_claim_that_cannot_be_narrowed_stops_the_driver() }
);
source_test!(
    session_tree_mandatory_a_session_may_not_open_a_browser_it_cannot_own,
    "tests/test_session_tree_mandatory.py::test_a_session_may_not_open_a_browser_it_cannot_own",
    { lifecycle::session_tree_mandatory_a_session_may_not_open_a_browser_it_cannot_own() }
);
source_test!(
    session_tree_mandatory_a_driver_that_started_in_no_tree_is_stopped,
    "tests/test_session_tree_mandatory.py::test_a_driver_that_started_in_no_tree_is_stopped",
    { lifecycle::session_tree_mandatory_a_driver_that_started_in_no_tree_is_stopped() }
);
source_test!(
    session_ownership_a_job_that_cannot_be_queried_is_not_empty,
    "tests/test_session_ownership.py::test_a_job_that_cannot_be_queried_is_not_empty",
    { lifecycle::session_ownership_a_job_that_cannot_be_queried_is_not_empty() }
);
#[cfg(unix)]
source_test!(
    owned_tree_a_group_of_corpses_is_not_a_running_browser,
    "tests/test_owned_tree.py::test_a_group_of_corpses_is_not_a_running_browser",
    { platform::owned_tree_a_group_of_corpses_is_not_a_running_browser() }
);
source_test!(
    owned_tree_a_job_with_no_verified_identity_refuses_to_stop,
    "tests/test_owned_tree.py::test_a_job_with_no_verified_identity_refuses_to_stop",
    { platform::owned_tree_a_job_with_no_verified_identity_refuses_to_stop() }
);
source_test!(
    owned_tree_a_job_records_the_tree_beside_the_pid,
    "tests/test_owned_tree.py::test_a_job_records_the_tree_beside_the_pid",
    { platform::owned_tree_a_job_records_the_tree_beside_the_pid() }
);
source_test!(
    owned_tree_a_child_that_exits_before_it_can_be_named_records_its_outcome,
    "tests/test_owned_tree.py::test_a_child_that_exits_before_it_can_be_named_records_its_outcome",
    { platform::owned_tree_a_child_that_exits_before_it_can_be_named_records_its_outcome() }
);
#[cfg(unix)]
source_test!(
    owned_tree_a_job_that_could_not_be_identified_refuses_to_stop,
    "tests/test_owned_tree.py::test_a_job_that_could_not_be_identified_refuses_to_stop",
    { platform::owned_tree_a_job_that_could_not_be_identified_refuses_to_stop() }
);
source_test!(
    owned_tree_a_finished_job_that_left_something_running_is_not_called_finished,
    "tests/test_owned_tree.py::test_a_finished_job_that_left_something_running_is_not_called_finished",
    { platform::owned_tree_a_finished_job_that_left_something_running_is_not_called_finished() }
);
#[cfg(windows)]
source_test!(
    owned_tree_every_kernel32_call_is_bound_and_the_library_is_one_object,
    "tests/test_owned_tree.py::test_every_kernel32_call_is_bound_and_the_library_is_one_object",
    { platform::owned_tree_every_kernel32_call_is_bound_and_the_library_is_one_object() }
);
#[cfg(windows)]
source_test!(
    session_ownership_a_session_that_cannot_be_owned_is_not_spawned,
    "tests/test_session_ownership.py::test_a_session_that_cannot_be_owned_is_not_spawned",
    { platform::session_ownership_a_session_that_cannot_be_owned_is_not_spawned() }
);
#[cfg(windows)]
source_test!(
    session_ownership_a_child_that_cannot_be_put_in_its_job_is_stopped,
    "tests/test_session_ownership.py::test_a_child_that_cannot_be_put_in_its_job_is_stopped",
    { platform::session_ownership_a_child_that_cannot_be_put_in_its_job_is_stopped() }
);
#[cfg(windows)]
source_test!(
    session_tree_mandatory_a_driver_that_cannot_be_put_in_a_job_is_stopped,
    "tests/test_session_tree_mandatory.py::test_a_driver_that_cannot_be_put_in_a_job_is_stopped",
    { platform::session_tree_mandatory_a_driver_that_cannot_be_put_in_a_job_is_stopped() }
);
#[cfg(windows)]
source_test!(
    session_tree_mandatory_a_job_that_cannot_be_created_refuses_before_anything_starts,
    "tests/test_session_tree_mandatory.py::test_a_job_that_cannot_be_created_refuses_before_anything_starts",
    {
        platform::session_tree_mandatory_a_job_that_cannot_be_created_refuses_before_anything_starts(
        )
    }
);
source_test!(
    proved_dead_a_child_that_dies_between_the_poll_and_the_signal_is_fine,
    "tests/test_proved_dead.py::test_a_child_that_dies_between_the_poll_and_the_signal_is_fine",
    { platform::proved_dead_a_child_that_dies_between_the_poll_and_the_signal_is_fine() }
);
