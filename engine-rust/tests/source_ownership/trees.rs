use super::*;

#[path = "trees/claims.rs"]
mod claims;
#[path = "natural_refinement.rs"]
mod natural_refinement;
#[path = "trees/observation.rs"]
mod observation;
#[path = "trees/ownership.rs"]
mod ownership;
#[path = "trees/proved_dead.rs"]
mod proved_dead;

source_test!(
    session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_8a56c62e,
    "tests/test_session_ownership.py::test_a_claim_that_cannot_be_read_refuses_a_second_open[truncated json]",
    { claims::session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_8a56c62e() }
);
source_test!(
    session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_f109e370,
    "tests/test_session_ownership.py::test_a_claim_that_cannot_be_read_refuses_a_second_open[a list, not a record]",
    { claims::session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_f109e370() }
);
source_test!(
    session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_aeb779e8,
    "tests/test_session_ownership.py::test_a_claim_that_cannot_be_read_refuses_a_second_open[a pid that is not a number]",
    { claims::session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_aeb779e8() }
);
source_test!(
    session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_73078977,
    "tests/test_session_ownership.py::test_a_claim_that_cannot_be_read_refuses_a_second_open[a tree that is not an object]",
    { claims::session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_73078977() }
);
source_test!(
    session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_bd1c038a,
    "tests/test_session_ownership.py::test_a_claim_that_cannot_be_read_refuses_a_second_open[a kind that is not a string]",
    { claims::session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_bd1c038a() }
);
source_test!(
    session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_c516fd5a,
    "tests/test_session_ownership.py::test_a_claim_that_cannot_be_read_refuses_a_second_open[a pgid that is not a number]",
    { claims::session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_c516fd5a() }
);
source_test!(
    session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_9b889f0c,
    "tests/test_session_ownership.py::test_a_claim_that_cannot_be_read_refuses_a_second_open[a job whose name is a number]",
    { claims::session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_9b889f0c() }
);
source_test!(
    session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_c97cb40c,
    "tests/test_session_ownership.py::test_a_claim_that_cannot_be_read_refuses_a_second_open[a session id that is not a string]",
    { claims::session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_c97cb40c() }
);
source_test!(
    session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_0b95bb7e,
    "tests/test_session_ownership.py::test_a_claim_that_cannot_be_read_refuses_a_second_open[no identity at all]",
    { claims::session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_0b95bb7e() }
);
source_test!(
    session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_be5b1f90,
    "tests/test_session_ownership.py::test_a_claim_that_cannot_be_read_refuses_a_second_open[a 0.26-era leader-only claim]",
    { claims::session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_be5b1f90() }
);
source_test!(
    session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_702c4b38,
    "tests/test_session_ownership.py::test_a_claim_that_cannot_be_read_refuses_a_second_open[a leader-only claim with no tree key at all]",
    { claims::session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_702c4b38() }
);
source_test!(
    session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_bce51e2f,
    "tests/test_session_ownership.py::test_a_claim_that_cannot_be_read_refuses_a_second_open[a kind this build does not know]",
    { claims::session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_bce51e2f() }
);
source_test!(
    session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_a4bbdae9,
    "tests/test_session_ownership.py::test_a_claim_that_cannot_be_read_refuses_a_second_open[the other platform's kind]",
    { claims::session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_a4bbdae9() }
);
source_test!(
    session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_634e5411,
    "tests/test_session_ownership.py::test_a_claim_that_cannot_be_read_refuses_a_second_open[an empty session id]",
    { claims::session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_634e5411() }
);
source_test!(
    session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_0f378ae4,
    "tests/test_session_ownership.py::test_a_claim_that_cannot_be_read_refuses_a_second_open[a token of the wrong shape]",
    { claims::session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_0f378ae4() }
);
source_test!(
    session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_34f82ab9,
    "tests/test_session_ownership.py::test_a_claim_that_cannot_be_read_refuses_a_second_open[a pgid that is a boolean]",
    { claims::session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_34f82ab9() }
);
source_test!(
    session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_cdc1a912,
    "tests/test_session_ownership.py::test_a_claim_that_cannot_be_read_refuses_a_second_open[a job with an empty name]",
    { claims::session_ownership_a_claim_that_cannot_be_read_refuses_a_second_open_cdc1a912() }
);
source_test!(
    session_ownership_a_claim_this_machine_cannot_check_is_not_free,
    "tests/test_session_ownership.py::test_a_claim_this_machine_cannot_check_is_not_free",
    { claims::session_ownership_a_claim_this_machine_cannot_check_is_not_free() }
);
source_test!(
    session_ownership_an_unreadable_claim_says_what_a_person_has_to_do,
    "tests/test_session_ownership.py::test_an_unreadable_claim_says_what_a_person_has_to_do",
    { claims::session_ownership_an_unreadable_claim_says_what_a_person_has_to_do() }
);
source_test!(
    session_ownership_a_claim_that_is_simply_absent_still_opens,
    "tests/test_session_ownership.py::test_a_claim_that_is_simply_absent_still_opens",
    { claims::session_ownership_a_claim_that_is_simply_absent_still_opens() }
);
source_test!(
    session_ownership_an_unevaluable_claim_says_it_is_the_record_that_is_wrong,
    "tests/test_session_ownership.py::test_an_unevaluable_claim_says_it_is_the_record_that_is_wrong",
    { claims::session_ownership_an_unevaluable_claim_says_it_is_the_record_that_is_wrong() }
);
source_test!(
    session_tree_mandatory_the_claim_names_the_new_tree_before_the_launch_returns,
    "tests/test_session_tree_mandatory.py::test_the_claim_names_the_new_tree_before_the_launch_returns",
    { claims::session_tree_mandatory_the_claim_names_the_new_tree_before_the_launch_returns() }
);
source_test!(
    session_ownership_each_session_writes_its_own_identity,
    "tests/test_session_ownership.py::test_each_session_writes_its_own_identity",
    { ownership::session_ownership_each_session_writes_its_own_identity() }
);
source_test!(
    session_ownership_two_sessions_in_one_host_get_distinct_trees,
    "tests/test_session_ownership.py::test_two_sessions_in_one_host_get_distinct_trees",
    { ownership::session_ownership_two_sessions_in_one_host_get_distinct_trees() }
);
source_test!(
    session_ownership_two_profiles_in_one_process_do_not_hold_each_other,
    "tests/test_session_ownership.py::test_two_profiles_in_one_process_do_not_hold_each_other",
    { ownership::session_ownership_two_profiles_in_one_process_do_not_hold_each_other() }
);
source_test!(
    session_ownership_a_current_claim_is_recoverable_once_its_tree_is_empty,
    "tests/test_session_ownership.py::test_a_current_claim_is_recoverable_once_its_tree_is_empty",
    { ownership::session_ownership_a_current_claim_is_recoverable_once_its_tree_is_empty() }
);
source_test!(
    session_ownership_a_claim_is_not_released_while_its_own_tree_holds_something,
    "tests/test_session_ownership.py::test_a_claim_is_not_released_while_its_own_tree_holds_something",
    { ownership::session_ownership_a_claim_is_not_released_while_its_own_tree_holds_something() }
);
source_test!(
    session_ownership_a_failure_before_the_browser_leaves_nothing_owned,
    "tests/test_session_ownership.py::test_a_failure_before_the_browser_leaves_nothing_owned",
    { ownership::session_ownership_a_failure_before_the_browser_leaves_nothing_owned() }
);
source_test!(
    session_ownership_a_browser_that_was_closed_again_does_not_keep_the_profile,
    "tests/test_session_ownership.py::test_a_browser_that_was_closed_again_does_not_keep_the_profile",
    { ownership::session_ownership_a_browser_that_was_closed_again_does_not_keep_the_profile() }
);
source_test!(
    session_ownership_an_inner_session_does_not_answer_for_the_one_around_it,
    "tests/test_session_ownership.py::test_an_inner_session_does_not_answer_for_the_one_around_it",
    { ownership::session_ownership_an_inner_session_does_not_answer_for_the_one_around_it() }
);
source_test!(
    owned_tree_a_spawned_session_owns_what_it_starts,
    "tests/test_owned_tree.py::test_a_spawned_session_owns_what_it_starts",
    { ownership::owned_tree_a_spawned_session_owns_what_it_starts() }
);
source_test!(
    owned_tree_the_tree_survives_its_leader,
    "tests/test_owned_tree.py::test_the_tree_survives_its_leader",
    { ownership::owned_tree_the_tree_survives_its_leader() }
);
source_test!(
    owned_tree_ending_a_session_ends_the_whole_tree,
    "tests/test_owned_tree.py::test_ending_a_session_ends_the_whole_tree",
    { ownership::owned_tree_ending_a_session_ends_the_whole_tree() }
);
#[cfg(unix)]
source_test!(
    owned_tree_the_tree_is_not_the_engines_own_process_group,
    "tests/test_owned_tree.py::test_the_tree_is_not_the_engines_own_process_group",
    { ownership::owned_tree_the_tree_is_not_the_engines_own_process_group() }
);
source_test!(
    owned_tree_an_unverified_tree_is_never_signalled,
    "tests/test_owned_tree.py::test_an_unverified_tree_is_never_signalled",
    { ownership::owned_tree_an_unverified_tree_is_never_signalled() }
);
source_test!(
    proved_dead_a_child_that_survives_the_kill_is_not_reported_as_stopped,
    "tests/test_proved_dead.py::test_a_child_that_survives_the_kill_is_not_reported_as_stopped",
    { proved_dead::proved_dead_a_child_that_survives_the_kill_is_not_reported_as_stopped() }
);
source_test!(
    proved_dead_a_signal_that_is_refused_is_not_reported_as_stopped,
    "tests/test_proved_dead.py::test_a_signal_that_is_refused_is_not_reported_as_stopped",
    { proved_dead::proved_dead_a_signal_that_is_refused_is_not_reported_as_stopped() }
);
source_test!(
    proved_dead_a_job_that_ignores_the_first_signal_is_escalated,
    "tests/test_proved_dead.py::test_a_job_that_ignores_the_first_signal_is_escalated",
    { proved_dead::proved_dead_a_job_that_ignores_the_first_signal_is_escalated() }
);
source_test!(
    proved_dead_a_job_that_cannot_be_killed_is_not_recorded_as_stopped,
    "tests/test_proved_dead.py::test_a_job_that_cannot_be_killed_is_not_recorded_as_stopped",
    { proved_dead::proved_dead_a_job_that_cannot_be_killed_is_not_recorded_as_stopped() }
);
source_test!(
    session_ownership_a_claim_that_cannot_be_read_refuses_every_destructive_operation,
    "tests/test_session_ownership.py::test_a_claim_that_cannot_be_read_refuses_every_destructive_operation",
    {
        proved_dead::session_ownership_a_claim_that_cannot_be_read_refuses_every_destructive_operation()
    }
);
source_test!(
    session_ownership_a_destructive_operation_refuses_our_own_standing_claim,
    "tests/test_session_ownership.py::test_a_destructive_operation_refuses_our_own_standing_claim",
    { proved_dead::session_ownership_a_destructive_operation_refuses_our_own_standing_claim() }
);
source_test!(
    session_ownership_the_public_session_delete_honours_the_durable_claim,
    "tests/test_session_ownership.py::test_the_public_session_delete_honours_the_durable_claim",
    { proved_dead::session_ownership_the_public_session_delete_honours_the_durable_claim() }
);
#[cfg(target_os = "linux")]
source_test!(
    posix_observation_errors_real_running_child_is_not_declared_gone_when_its_stat_is_unreadable_3fdba35f,
    "tests/test_posix_observation_errors.py::test_real_running_child_is_not_declared_gone_when_its_stat_is_unreadable[13]",
    { observation::posix_observation_errors_real_running_child_is_not_declared_gone_when_its_stat_is_unreadable_3fdba35f() }
);
#[cfg(target_os = "linux")]
source_test!(
    posix_observation_errors_real_running_child_is_not_declared_gone_when_its_stat_is_unreadable_ef2d127d,
    "tests/test_posix_observation_errors.py::test_real_running_child_is_not_declared_gone_when_its_stat_is_unreadable[5]",
    { observation::posix_observation_errors_real_running_child_is_not_declared_gone_when_its_stat_is_unreadable_ef2d127d() }
);
#[cfg(target_os = "linux")]
source_test!(
    posix_observation_errors_bad_stat_text_is_unknown_not_a_zombie,
    "tests/test_posix_observation_errors.py::test_bad_stat_text_is_unknown_not_a_zombie",
    { observation::posix_observation_errors_bad_stat_text_is_unknown_not_a_zombie() }
);
#[cfg(target_os = "linux")]
source_test!(
    posix_observation_errors_process_table_listing_failure_is_unknown,
    "tests/test_posix_observation_errors.py::test_process_table_listing_failure_is_unknown",
    { observation::posix_observation_errors_process_table_listing_failure_is_unknown() }
);
#[cfg(target_os = "linux")]
source_test!(
    posix_observation_errors_disappearing_procfs_entry_is_not_an_observation_error,
    "tests/test_posix_observation_errors.py::test_disappearing_procfs_entry_is_not_an_observation_error",
    {
        observation::posix_observation_errors_disappearing_procfs_entry_is_not_an_observation_error(
        )
    }
);
source_test!(
    process_observation_errors_only_esrch_proves_the_group_gone_a68a6ebf,
    "tests/test_process_observation_errors.py::test_only_esrch_proves_the_group_gone[EINVAL]",
    { observation::process_observation_errors_only_esrch_proves_the_group_gone_a68a6ebf() }
);
source_test!(
    process_observation_errors_only_esrch_proves_the_group_gone_fdd16eb6,
    "tests/test_process_observation_errors.py::test_only_esrch_proves_the_group_gone[EIO]",
    { observation::process_observation_errors_only_esrch_proves_the_group_gone_fdd16eb6() }
);
source_test!(
    process_observation_errors_only_esrch_proves_the_group_gone_2768196b,
    "tests/test_process_observation_errors.py::test_only_esrch_proves_the_group_gone[ESRCH]",
    { observation::process_observation_errors_only_esrch_proves_the_group_gone_2768196b() }
);
source_test!(
    process_observation_errors_only_esrch_proves_the_group_gone_7ac8d0a2,
    "tests/test_process_observation_errors.py::test_only_esrch_proves_the_group_gone[EPERM]",
    { observation::process_observation_errors_only_esrch_proves_the_group_gone_7ac8d0a2() }
);
source_test!(
    process_observation_errors_only_esrch_proves_the_group_gone_86d90d7c,
    "tests/test_process_observation_errors.py::test_only_esrch_proves_the_group_gone[probe-ok]",
    { observation::process_observation_errors_only_esrch_proves_the_group_gone_86d90d7c() }
);
#[cfg(unix)]
source_test!(
    posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_fe6fb04d,
    "tests/test_posix_observation_errors.py::test_ps_fallback_checks_exit_and_row_integrity[1-123 S 123\\n-True]",
    { observation::posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_fe6fb04d() }
);
#[cfg(unix)]
source_test!(
    posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_c112a7f1,
    "tests/test_posix_observation_errors.py::test_ps_fallback_checks_exit_and_row_integrity[0-invalid-row\\n-True]",
    { observation::posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_c112a7f1() }
);
#[cfg(unix)]
source_test!(
    posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_ca03908d,
    "tests/test_posix_observation_errors.py::test_ps_fallback_checks_exit_and_row_integrity[0-123 Z 123\\n-False]",
    { observation::posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_ca03908d() }
);
#[cfg(unix)]
source_test!(
    posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_612fc93e,
    "tests/test_posix_observation_errors.py::test_ps_fallback_checks_exit_and_row_integrity[0-123 Z+ 123\\n-False]",
    { observation::posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_612fc93e() }
);
#[cfg(unix)]
source_test!(
    posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_dfe34cc5,
    "tests/test_posix_observation_errors.py::test_ps_fallback_checks_exit_and_row_integrity[0-123 S 123\\n-True]",
    { observation::posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_dfe34cc5() }
);
#[cfg(unix)]
source_test!(
    posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_3eaa024c,
    "tests/test_posix_observation_errors.py::test_ps_fallback_checks_exit_and_row_integrity[0-123 S 0\\n-True]",
    { observation::posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_3eaa024c() }
);
#[cfg(unix)]
source_test!(
    posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_3ecfa790,
    "tests/test_posix_observation_errors.py::test_ps_fallback_checks_exit_and_row_integrity[0-987 S 987\\n-False]",
    { observation::posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_3ecfa790() }
);
#[cfg(unix)]
source_test!(
    posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_8c22ac29,
    "tests/test_posix_observation_errors.py::test_ps_fallback_checks_exit_and_row_integrity[0--True]",
    { observation::posix_observation_errors_ps_fallback_checks_exit_and_row_integrity_8c22ac29() }
);
#[cfg(unix)]
source_test!(
    posix_observation_errors_probe_disappearance_and_permission_controls_1b2e813d,
    "tests/test_posix_observation_errors.py::test_probe_disappearance_and_permission_controls[3-False]",
    {
        observation::posix_observation_errors_probe_disappearance_and_permission_controls_1b2e813d()
    }
);
#[cfg(unix)]
source_test!(
    posix_observation_errors_probe_disappearance_and_permission_controls_743549ca,
    "tests/test_posix_observation_errors.py::test_probe_disappearance_and_permission_controls[13-True]",
    {
        observation::posix_observation_errors_probe_disappearance_and_permission_controls_743549ca()
    }
);
