use super::*;
#[path = "auth/policy_strictness.rs"]
mod policy_strictness;
#[path = "auth/policy_upgrade_and_runtime.rs"]
mod policy_upgrade_and_runtime;
#[path = "auth/tokens_and_fail_closed.rs"]
mod tokens_and_fail_closed;

source_test!(
    api_tokens_test_the_value_is_never_written_to_disk,
    "tests/test_api_tokens.py::test_the_value_is_never_written_to_disk",
    { tokens_and_fail_closed::api_tokens_test_the_value_is_never_written_to_disk() }
);
source_test!(
    api_tokens_test_verify_matches_only_the_right_token,
    "tests/test_api_tokens.py::test_verify_matches_only_the_right_token",
    { tokens_and_fail_closed::api_tokens_test_verify_matches_only_the_right_token() }
);
source_test!(
    api_tokens_test_using_a_token_records_when,
    "tests/test_api_tokens.py::test_using_a_token_records_when",
    { tokens_and_fail_closed::api_tokens_test_using_a_token_records_when() }
);
source_test!(
    api_tokens_test_a_corrupt_token_file_does_not_lock_everything_out,
    "tests/test_api_tokens.py::test_a_corrupt_token_file_does_not_lock_everything_out",
    { tokens_and_fail_closed::api_tokens_test_a_corrupt_token_file_does_not_lock_everything_out() }
);
source_test!(
    api_tokens_test_with_no_tokens_and_no_env_var_the_api_is_open,
    "tests/test_api_tokens.py::test_with_no_tokens_and_no_env_var_the_api_is_open",
    { tokens_and_fail_closed::api_tokens_test_with_no_tokens_and_no_env_var_the_api_is_open() }
);
source_test!(
    api_tokens_test_minting_a_token_turns_auth_on,
    "tests/test_api_tokens.py::test_minting_a_token_turns_auth_on",
    { tokens_and_fail_closed::api_tokens_test_minting_a_token_turns_auth_on() }
);
source_test!(
    api_tokens_test_a_named_token_opens_the_api,
    "tests/test_api_tokens.py::test_a_named_token_opens_the_api",
    { tokens_and_fail_closed::api_tokens_test_a_named_token_opens_the_api() }
);
source_test!(
    api_tokens_test_revoking_one_token_leaves_the_others_working,
    "tests/test_api_tokens.py::test_revoking_one_token_leaves_the_others_working",
    { tokens_and_fail_closed::api_tokens_test_revoking_one_token_leaves_the_others_working() }
);
source_test!(
    api_tokens_test_the_env_var_keeps_working_after_a_named_token_exists,
    "tests/test_api_tokens.py::test_the_env_var_keeps_working_after_a_named_token_exists",
    {
        tokens_and_fail_closed::api_tokens_test_the_env_var_keeps_working_after_a_named_token_exists(
        )
    }
);
source_test!(
    api_tokens_test_revoking_every_named_token_does_not_reopen_a_locked_server,
    "tests/test_api_tokens.py::test_revoking_every_named_token_does_not_reopen_a_locked_server",
    {
        tokens_and_fail_closed::api_tokens_test_revoking_every_named_token_does_not_reopen_a_locked_server()
    }
);
source_test!(
    api_tokens_test_the_listing_never_returns_a_hash_or_a_value,
    "tests/test_api_tokens.py::test_the_listing_never_returns_a_hash_or_a_value",
    { tokens_and_fail_closed::api_tokens_test_the_listing_never_returns_a_hash_or_a_value() }
);
source_test!(
    api_tokens_test_the_listing_says_whether_the_env_var_is_also_in_play,
    "tests/test_api_tokens.py::test_the_listing_says_whether_the_env_var_is_also_in_play",
    {
        tokens_and_fail_closed::api_tokens_test_the_listing_says_whether_the_env_var_is_also_in_play(
        )
    }
);
source_test!(
    api_tokens_test_a_token_must_be_named,
    "tests/test_api_tokens.py::test_a_token_must_be_named",
    { tokens_and_fail_closed::api_tokens_test_a_token_must_be_named() }
);
source_test!(
    api_tokens_test_a_duplicate_name_is_refused,
    "tests/test_api_tokens.py::test_a_duplicate_name_is_refused",
    { tokens_and_fail_closed::api_tokens_test_a_duplicate_name_is_refused() }
);
source_test!(
    api_tokens_test_the_value_comes_back_exactly_once,
    "tests/test_api_tokens.py::test_the_value_comes_back_exactly_once",
    { tokens_and_fail_closed::api_tokens_test_the_value_comes_back_exactly_once() }
);
source_test!(
    api_tokens_test_the_config_reports_how_many_proxies_are_stored,
    "tests/test_api_tokens.py::test_the_config_reports_how_many_proxies_are_stored",
    { tokens_and_fail_closed::api_tokens_test_the_config_reports_how_many_proxies_are_stored() }
);
source_test!(
    auth_fail_closed_test_a_fresh_install_is_not_protected,
    "tests/test_auth_fail_closed.py::test_a_fresh_install_is_not_protected",
    { tokens_and_fail_closed::auth_fail_closed_test_a_fresh_install_is_not_protected() }
);
source_test!(
    auth_fail_closed_test_minting_the_first_token_turns_protection_on,
    "tests/test_auth_fail_closed.py::test_minting_the_first_token_turns_protection_on",
    { tokens_and_fail_closed::auth_fail_closed_test_minting_the_first_token_turns_protection_on() }
);
source_test!(
    auth_fail_closed_test_protection_survives_revoking_the_last_token,
    "tests/test_auth_fail_closed.py::test_protection_survives_revoking_the_last_token",
    { tokens_and_fail_closed::auth_fail_closed_test_protection_survives_revoking_the_last_token() }
);
source_test!(
    auth_fail_closed_test_protection_survives_the_file_being_deleted,
    "tests/test_auth_fail_closed.py::test_protection_survives_the_file_being_deleted",
    { tokens_and_fail_closed::auth_fail_closed_test_protection_survives_the_file_being_deleted() }
);
source_test!(
    auth_fail_closed_test_unreadable_storage_is_not_an_empty_list_not_json_at_all_b491c9,
    "tests/test_auth_fail_closed.py::test_unreadable_storage_is_not_an_empty_list[{not json at all]",
    {
        tokens_and_fail_closed::auth_fail_closed_test_unreadable_storage_is_not_an_empty_list_not_json_at_all_b491c9()
    }
);
source_test!(
    auth_fail_closed_test_unreadable_storage_is_not_an_empty_list_tokens_54c8d6,
    "tests/test_auth_fail_closed.py::test_unreadable_storage_is_not_an_empty_list[{\"tokens\": []}]",
    {
        tokens_and_fail_closed::auth_fail_closed_test_unreadable_storage_is_not_an_empty_list_tokens_54c8d6()
    }
);
source_test!(
    auth_fail_closed_test_unreadable_storage_is_not_an_empty_list_null_658aa5,
    "tests/test_auth_fail_closed.py::test_unreadable_storage_is_not_an_empty_list[null]",
    {
        tokens_and_fail_closed::auth_fail_closed_test_unreadable_storage_is_not_an_empty_list_null_658aa5()
    }
);
source_test!(
    auth_fail_closed_test_unreadable_storage_is_not_an_empty_list_a_string_5b27e0,
    "tests/test_auth_fail_closed.py::test_unreadable_storage_is_not_an_empty_list[\"a string\"]",
    {
        tokens_and_fail_closed::auth_fail_closed_test_unreadable_storage_is_not_an_empty_list_a_string_5b27e0()
    }
);
source_test!(
    auth_fail_closed_test_unreadable_storage_is_not_an_empty_list_42_d87839,
    "tests/test_auth_fail_closed.py::test_unreadable_storage_is_not_an_empty_list[42]",
    {
        tokens_and_fail_closed::auth_fail_closed_test_unreadable_storage_is_not_an_empty_list_42_d87839()
    }
);
source_test!(
    auth_fail_closed_test_a_valid_empty_list_is_still_empty,
    "tests/test_auth_fail_closed.py::test_a_valid_empty_list_is_still_empty",
    { tokens_and_fail_closed::auth_fail_closed_test_a_valid_empty_list_is_still_empty() }
);
source_test!(
    auth_fail_closed_test_revoking_the_last_token_is_refused_without_an_alternative,
    "tests/test_auth_fail_closed.py::test_revoking_the_last_token_is_refused_without_an_alternative",
    {
        tokens_and_fail_closed::auth_fail_closed_test_revoking_the_last_token_is_refused_without_an_alternative()
    }
);
source_test!(
    auth_fail_closed_test_a_second_token_makes_the_first_revocable,
    "tests/test_auth_fail_closed.py::test_a_second_token_makes_the_first_revocable",
    { tokens_and_fail_closed::auth_fail_closed_test_a_second_token_makes_the_first_revocable() }
);
source_test!(
    auth_fail_closed_test_protection_can_be_turned_off_deliberately,
    "tests/test_auth_fail_closed.py::test_protection_can_be_turned_off_deliberately",
    { tokens_and_fail_closed::auth_fail_closed_test_protection_can_be_turned_off_deliberately() }
);
source_test!(
    auth_fail_closed_test_the_marker_is_not_the_token_file,
    "tests/test_auth_fail_closed.py::test_the_marker_is_not_the_token_file",
    { tokens_and_fail_closed::auth_fail_closed_test_the_marker_is_not_the_token_file() }
);
source_test!(
    auth_policy_strictness_test_a_falsey_policy_value_does_not_open_the_service_null_1a1ad1,
    "tests/test_auth_policy_strictness.py::test_a_falsey_policy_value_does_not_open_the_service[null]",
    {
        policy_strictness::auth_policy_strictness_test_a_falsey_policy_value_does_not_open_the_service_null_1a1ad1()
    }
);
source_test!(
    auth_policy_strictness_test_a_falsey_policy_value_does_not_open_the_service_0_3db2a1,
    "tests/test_auth_policy_strictness.py::test_a_falsey_policy_value_does_not_open_the_service[0]",
    {
        policy_strictness::auth_policy_strictness_test_a_falsey_policy_value_does_not_open_the_service_0_3db2a1()
    }
);
source_test!(
    auth_policy_strictness_test_a_falsey_policy_value_does_not_open_the_service_cbab8e,
    "tests/test_auth_policy_strictness.py::test_a_falsey_policy_value_does_not_open_the_service[\"\"]",
    {
        policy_strictness::auth_policy_strictness_test_a_falsey_policy_value_does_not_open_the_service_cbab8e()
    }
);
source_test!(
    auth_policy_strictness_test_a_falsey_policy_value_does_not_open_the_service_84aa7e,
    "tests/test_auth_policy_strictness.py::test_a_falsey_policy_value_does_not_open_the_service[[]]",
    {
        policy_strictness::auth_policy_strictness_test_a_falsey_policy_value_does_not_open_the_service_84aa7e()
    }
);
source_test!(
    auth_policy_strictness_test_a_falsey_policy_value_does_not_open_the_service_f091cc,
    "tests/test_auth_policy_strictness.py::test_a_falsey_policy_value_does_not_open_the_service[{}]",
    {
        policy_strictness::auth_policy_strictness_test_a_falsey_policy_value_does_not_open_the_service_f091cc()
    }
);
source_test!(
    auth_policy_strictness_test_a_falsey_policy_value_does_not_open_the_service_false_e8a12f,
    "tests/test_auth_policy_strictness.py::test_a_falsey_policy_value_does_not_open_the_service[\"false\"]",
    {
        policy_strictness::auth_policy_strictness_test_a_falsey_policy_value_does_not_open_the_service_false_e8a12f()
    }
);
source_test!(
    auth_policy_strictness_test_a_falsey_policy_value_does_not_open_the_service_0_0_17df9c,
    "tests/test_auth_policy_strictness.py::test_a_falsey_policy_value_does_not_open_the_service[0.0]",
    {
        policy_strictness::auth_policy_strictness_test_a_falsey_policy_value_does_not_open_the_service_0_0_17df9c()
    }
);
source_test!(
    auth_policy_strictness_test_only_a_real_boolean_false_opens_it,
    "tests/test_auth_policy_strictness.py::test_only_a_real_boolean_false_opens_it",
    { policy_strictness::auth_policy_strictness_test_only_a_real_boolean_false_opens_it() }
);
source_test!(
    auth_policy_strictness_test_a_real_boolean_true_protects,
    "tests/test_auth_policy_strictness.py::test_a_real_boolean_true_protects",
    { policy_strictness::auth_policy_strictness_test_a_real_boolean_true_protects() }
);
source_test!(
    auth_policy_strictness_test_a_damaged_document_is_ambiguous_not_open_not_json_8da48b,
    "tests/test_auth_policy_strictness.py::test_a_damaged_document_is_ambiguous_not_open[{not json]",
    {
        policy_strictness::auth_policy_strictness_test_a_damaged_document_is_ambiguous_not_open_not_json_8da48b()
    }
);
source_test!(
    auth_policy_strictness_test_a_damaged_document_is_ambiguous_not_open_5e972b,
    "tests/test_auth_policy_strictness.py::test_a_damaged_document_is_ambiguous_not_open[[]]",
    {
        policy_strictness::auth_policy_strictness_test_a_damaged_document_is_ambiguous_not_open_5e972b()
    }
);
source_test!(
    auth_policy_strictness_test_a_damaged_document_is_ambiguous_not_open_a_string_e9b2a7,
    "tests/test_auth_policy_strictness.py::test_a_damaged_document_is_ambiguous_not_open[\"a string\"]",
    {
        policy_strictness::auth_policy_strictness_test_a_damaged_document_is_ambiguous_not_open_a_string_e9b2a7()
    }
);
source_test!(
    auth_policy_strictness_test_a_damaged_document_is_ambiguous_not_open_17_5c2049,
    "tests/test_auth_policy_strictness.py::test_a_damaged_document_is_ambiguous_not_open[17]",
    {
        policy_strictness::auth_policy_strictness_test_a_damaged_document_is_ambiguous_not_open_17_5c2049()
    }
);
source_test!(
    auth_policy_strictness_test_no_document_is_absent_not_open,
    "tests/test_auth_policy_strictness.py::test_no_document_is_absent_not_open",
    { policy_strictness::auth_policy_strictness_test_no_document_is_absent_not_open() }
);
source_test!(
    auth_policy_strictness_test_an_already_damaged_legacy_store_is_adopted,
    "tests/test_auth_policy_strictness.py::test_an_already_damaged_legacy_store_is_adopted",
    { policy_strictness::auth_policy_strictness_test_an_already_damaged_legacy_store_is_adopted() }
);
source_test!(
    auth_policy_strictness_test_deleting_a_damaged_legacy_file_after_adoption_stays_closed,
    "tests/test_auth_policy_strictness.py::test_deleting_a_damaged_legacy_file_after_adoption_stays_closed",
    {
        policy_strictness::auth_policy_strictness_test_deleting_a_damaged_legacy_file_after_adoption_stays_closed()
    }
);
source_test!(
    auth_policy_strictness_test_a_healthy_legacy_store_is_still_adopted,
    "tests/test_auth_policy_strictness.py::test_a_healthy_legacy_store_is_still_adopted",
    { policy_strictness::auth_policy_strictness_test_a_healthy_legacy_store_is_still_adopted() }
);
source_test!(
    auth_policy_strictness_test_adoption_leaves_an_existing_decision_alone,
    "tests/test_auth_policy_strictness.py::test_adoption_leaves_an_existing_decision_alone",
    { policy_strictness::auth_policy_strictness_test_adoption_leaves_an_existing_decision_alone() }
);
source_test!(
    auth_policy_strictness_test_a_new_install_is_not_adopted,
    "tests/test_auth_policy_strictness.py::test_a_new_install_is_not_adopted",
    { policy_strictness::auth_policy_strictness_test_a_new_install_is_not_adopted() }
);
source_test!(
    auth_policy_strictness_test_a_damaged_legacy_root_stays_closed_across_a_restart,
    "tests/test_auth_policy_strictness.py::test_a_damaged_legacy_root_stays_closed_across_a_restart",
    {
        policy_strictness::auth_policy_strictness_test_a_damaged_legacy_root_stays_closed_across_a_restart()
    }
);
source_test!(
    auth_policy_strictness_test_a_non_ascii_stored_hash_is_a_miss_not_an_exception_t_xf6k_xe9n_7158b5,
    "tests/test_auth_policy_strictness.py::test_a_non_ascii_stored_hash_is_a_miss_not_an_exception[t\\xf6k\\xe9n]",
    { policy_strictness::auth_policy_strictness_test_a_non_ascii_stored_hash_is_a_miss_not_an_exception_t_xf6k_xe9n_7158b5() }
);
source_test!(
    auth_policy_strictness_test_a_non_ascii_stored_hash_is_a_miss_not_an_exception_u5bc6_u7801_f3c71a,
    "tests/test_auth_policy_strictness.py::test_a_non_ascii_stored_hash_is_a_miss_not_an_exception[\\u5bc6\\u7801]",
    { policy_strictness::auth_policy_strictness_test_a_non_ascii_stored_hash_is_a_miss_not_an_exception_u5bc6_u7801_f3c71a() }
);
source_test!(
    auth_policy_strictness_test_a_non_ascii_stored_hash_is_a_miss_not_an_exception_plain_but_wrong_26bf26,
    "tests/test_auth_policy_strictness.py::test_a_non_ascii_stored_hash_is_a_miss_not_an_exception[plain-but-wrong]",
    { policy_strictness::auth_policy_strictness_test_a_non_ascii_stored_hash_is_a_miss_not_an_exception_plain_but_wrong_26bf26() }
);
source_test!(
    auth_policy_strictness_test_a_damaged_row_does_not_hide_a_healthy_one,
    "tests/test_auth_policy_strictness.py::test_a_damaged_row_does_not_hide_a_healthy_one",
    { policy_strictness::auth_policy_strictness_test_a_damaged_row_does_not_hide_a_healthy_one() }
);
source_test!(
    auth_policy_strictness_test_the_right_token_still_authenticates,
    "tests/test_auth_policy_strictness.py::test_the_right_token_still_authenticates",
    { policy_strictness::auth_policy_strictness_test_the_right_token_still_authenticates() }
);
source_test!(
    auth_policy_upgrade_test_a_legacy_root_is_protected_to_begin_with,
    "tests/test_auth_policy_upgrade.py::test_a_legacy_root_is_protected_to_begin_with",
    {
        policy_upgrade_and_runtime::auth_policy_upgrade_test_a_legacy_root_is_protected_to_begin_with()
    }
);
source_test!(
    auth_policy_upgrade_test_serving_a_legacy_root_records_the_policy,
    "tests/test_auth_policy_upgrade.py::test_serving_a_legacy_root_records_the_policy",
    {
        policy_upgrade_and_runtime::auth_policy_upgrade_test_serving_a_legacy_root_records_the_policy()
    }
);
source_test!(
    auth_policy_upgrade_test_losing_the_credentials_of_a_legacy_root_keeps_it_closed_lambda_deleting_tokens_json_20f327,
    "tests/test_auth_policy_upgrade.py::test_losing_the_credentials_of_a_legacy_root_keeps_it_closed[<lambda>-deleting tokens.json]",
    { policy_upgrade_and_runtime::auth_policy_upgrade_test_losing_the_credentials_of_a_legacy_root_keeps_it_closed_lambda_deleting_tokens_json_20f327() }
);
source_test!(
    auth_policy_upgrade_test_losing_the_credentials_of_a_legacy_root_keeps_it_closed_lambda_corrupting_tokens_json_310ab1,
    "tests/test_auth_policy_upgrade.py::test_losing_the_credentials_of_a_legacy_root_keeps_it_closed[<lambda>-corrupting tokens.json]",
    { policy_upgrade_and_runtime::auth_policy_upgrade_test_losing_the_credentials_of_a_legacy_root_keeps_it_closed_lambda_corrupting_tokens_json_310ab1() }
);
source_test!(
    auth_policy_upgrade_test_losing_the_credentials_of_a_legacy_root_keeps_it_closed_lambda_emptying_tokens_json_482c59,
    "tests/test_auth_policy_upgrade.py::test_losing_the_credentials_of_a_legacy_root_keeps_it_closed[<lambda>-emptying tokens.json]",
    { policy_upgrade_and_runtime::auth_policy_upgrade_test_losing_the_credentials_of_a_legacy_root_keeps_it_closed_lambda_emptying_tokens_json_482c59() }
);
source_test!(
    auth_policy_upgrade_test_losing_the_credentials_of_a_legacy_root_keeps_it_closed_lambda_reshaping_tokens_json_1194f7,
    "tests/test_auth_policy_upgrade.py::test_losing_the_credentials_of_a_legacy_root_keeps_it_closed[<lambda>-reshaping tokens.json]",
    { policy_upgrade_and_runtime::auth_policy_upgrade_test_losing_the_credentials_of_a_legacy_root_keeps_it_closed_lambda_reshaping_tokens_json_1194f7() }
);
source_test!(
    auth_policy_upgrade_test_the_policy_survives_a_restart_lambda_deleting_tokens_json_57ce8e,
    "tests/test_auth_policy_upgrade.py::test_the_policy_survives_a_restart[<lambda>-deleting tokens.json]",
    {
        policy_upgrade_and_runtime::auth_policy_upgrade_test_the_policy_survives_a_restart_lambda_deleting_tokens_json_57ce8e()
    }
);
source_test!(
    auth_policy_upgrade_test_the_policy_survives_a_restart_lambda_corrupting_tokens_json_cc4279,
    "tests/test_auth_policy_upgrade.py::test_the_policy_survives_a_restart[<lambda>-corrupting tokens.json]",
    {
        policy_upgrade_and_runtime::auth_policy_upgrade_test_the_policy_survives_a_restart_lambda_corrupting_tokens_json_cc4279()
    }
);
source_test!(
    auth_policy_upgrade_test_the_policy_survives_a_restart_lambda_emptying_tokens_json_cecb9b,
    "tests/test_auth_policy_upgrade.py::test_the_policy_survives_a_restart[<lambda>-emptying tokens.json]",
    {
        policy_upgrade_and_runtime::auth_policy_upgrade_test_the_policy_survives_a_restart_lambda_emptying_tokens_json_cecb9b()
    }
);
source_test!(
    auth_policy_upgrade_test_an_unreadable_credential_list_is_not_an_open_configuration,
    "tests/test_auth_policy_upgrade.py::test_an_unreadable_credential_list_is_not_an_open_configuration",
    {
        policy_upgrade_and_runtime::auth_policy_upgrade_test_an_unreadable_credential_list_is_not_an_open_configuration()
    }
);
source_test!(
    auth_policy_upgrade_test_a_damaged_policy_marker_is_not_an_open_configuration,
    "tests/test_auth_policy_upgrade.py::test_a_damaged_policy_marker_is_not_an_open_configuration",
    {
        policy_upgrade_and_runtime::auth_policy_upgrade_test_a_damaged_policy_marker_is_not_an_open_configuration()
    }
);
source_test!(
    auth_policy_upgrade_test_turning_protection_off_is_still_possible_and_explicit,
    "tests/test_auth_policy_upgrade.py::test_turning_protection_off_is_still_possible_and_explicit",
    {
        policy_upgrade_and_runtime::auth_policy_upgrade_test_turning_protection_off_is_still_possible_and_explicit()
    }
);
source_test!(
    auth_policy_upgrade_test_a_genuinely_new_install_is_open_and_unmarked,
    "tests/test_auth_policy_upgrade.py::test_a_genuinely_new_install_is_open_and_unmarked",
    {
        policy_upgrade_and_runtime::auth_policy_upgrade_test_a_genuinely_new_install_is_open_and_unmarked()
    }
);
source_test!(
    auth_policy_upgrade_test_an_environment_token_still_opens_a_locked_root,
    "tests/test_auth_policy_upgrade.py::test_an_environment_token_still_opens_a_locked_root",
    {
        policy_upgrade_and_runtime::auth_policy_upgrade_test_an_environment_token_still_opens_a_locked_root()
    }
);
source_test!(
    auth_policy_upgrade_test_adoption_does_not_disturb_a_store_that_already_has_a_marker,
    "tests/test_auth_policy_upgrade.py::test_adoption_does_not_disturb_a_store_that_already_has_a_marker",
    {
        policy_upgrade_and_runtime::auth_policy_upgrade_test_adoption_does_not_disturb_a_store_that_already_has_a_marker()
    }
);
source_test!(
    auth_runtime_test_minting_the_first_token_protects_the_running_app,
    "tests/test_auth_runtime.py::test_minting_the_first_token_protects_the_running_app",
    {
        policy_upgrade_and_runtime::auth_runtime_test_minting_the_first_token_protects_the_running_app()
    }
);
source_test!(
    auth_runtime_test_revoking_the_last_token_is_refused_rather_than_reopening,
    "tests/test_auth_runtime.py::test_revoking_the_last_token_is_refused_rather_than_reopening",
    {
        policy_upgrade_and_runtime::auth_runtime_test_revoking_the_last_token_is_refused_rather_than_reopening()
    }
);
source_test!(
    auth_runtime_test_the_env_token_makes_the_last_named_token_revocable,
    "tests/test_auth_runtime.py::test_the_env_token_makes_the_last_named_token_revocable",
    {
        policy_upgrade_and_runtime::auth_runtime_test_the_env_token_makes_the_last_named_token_revocable()
    }
);
source_test!(
    auth_runtime_test_a_revoked_token_stops_working_immediately,
    "tests/test_auth_runtime.py::test_a_revoked_token_stops_working_immediately",
    { policy_upgrade_and_runtime::auth_runtime_test_a_revoked_token_stops_working_immediately() }
);
source_test!(
    auth_runtime_test_the_dashboard_itself_stays_reachable_when_the_api_is_locked,
    "tests/test_auth_runtime.py::test_the_dashboard_itself_stays_reachable_when_the_api_is_locked",
    {
        policy_upgrade_and_runtime::auth_runtime_test_the_dashboard_itself_stays_reachable_when_the_api_is_locked()
    }
);
source_test!(
    auth_runtime_test_a_locked_api_never_advertises_a_wildcard_origin,
    "tests/test_auth_runtime.py::test_a_locked_api_never_advertises_a_wildcard_origin",
    {
        policy_upgrade_and_runtime::auth_runtime_test_a_locked_api_never_advertises_a_wildcard_origin()
    }
);
source_test!(
    auth_runtime_test_the_default_is_same_origin_not_a_wildcard,
    "tests/test_auth_runtime.py::test_the_default_is_same_origin_not_a_wildcard",
    { policy_upgrade_and_runtime::auth_runtime_test_the_default_is_same_origin_not_a_wildcard() }
);
source_test!(
    auth_runtime_test_creating_the_first_token_cannot_leave_a_wildcard_behind,
    "tests/test_auth_runtime.py::test_creating_the_first_token_cannot_leave_a_wildcard_behind",
    {
        policy_upgrade_and_runtime::auth_runtime_test_creating_the_first_token_cannot_leave_a_wildcard_behind()
    }
);
source_test!(
    auth_runtime_test_an_explicit_origin_is_honoured,
    "tests/test_auth_runtime.py::test_an_explicit_origin_is_honoured",
    { policy_upgrade_and_runtime::auth_runtime_test_an_explicit_origin_is_honoured() }
);
source_test!(
    auth_runtime_test_ready_answers_while_the_api_is_locked,
    "tests/test_auth_runtime.py::test_ready_answers_while_the_api_is_locked",
    { policy_upgrade_and_runtime::auth_runtime_test_ready_answers_while_the_api_is_locked() }
);
source_test!(
    auth_runtime_test_ready_says_when_no_token_is_needed,
    "tests/test_auth_runtime.py::test_ready_says_when_no_token_is_needed",
    { policy_upgrade_and_runtime::auth_runtime_test_ready_says_when_no_token_is_needed() }
);
source_test!(
    auth_runtime_test_ready_answers_with_an_env_token_too,
    "tests/test_auth_runtime.py::test_ready_answers_with_an_env_token_too",
    { policy_upgrade_and_runtime::auth_runtime_test_ready_answers_with_an_env_token_too() }
);
source_test!(
    auth_runtime_test_ready_exposes_nothing_protected,
    "tests/test_auth_runtime.py::test_ready_exposes_nothing_protected",
    { policy_upgrade_and_runtime::auth_runtime_test_ready_exposes_nothing_protected() }
);
source_test!(
    auth_runtime_test_health_is_still_protected,
    "tests/test_auth_runtime.py::test_health_is_still_protected",
    { policy_upgrade_and_runtime::auth_runtime_test_health_is_still_protected() }
);
source_test!(
    auth_runtime_test_a_non_loopback_bind_without_auth_is_refused_0_0_0_0_ea6e8a,
    "tests/test_auth_runtime.py::test_a_non_loopback_bind_without_auth_is_refused[0.0.0.0]",
    {
        policy_upgrade_and_runtime::auth_runtime_test_a_non_loopback_bind_without_auth_is_refused_0_0_0_0_ea6e8a()
    }
);
source_test!(
    auth_runtime_test_a_non_loopback_bind_without_auth_is_refused_d4f204,
    "tests/test_auth_runtime.py::test_a_non_loopback_bind_without_auth_is_refused[::]",
    {
        policy_upgrade_and_runtime::auth_runtime_test_a_non_loopback_bind_without_auth_is_refused_d4f204()
    }
);
source_test!(
    auth_runtime_test_a_non_loopback_bind_without_auth_is_refused_192_168_1_10_200a5c,
    "tests/test_auth_runtime.py::test_a_non_loopback_bind_without_auth_is_refused[192.168.1.10]",
    {
        policy_upgrade_and_runtime::auth_runtime_test_a_non_loopback_bind_without_auth_is_refused_192_168_1_10_200a5c()
    }
);
source_test!(
    auth_runtime_test_loopback_needs_no_token_127_0_0_1_1464d4,
    "tests/test_auth_runtime.py::test_loopback_needs_no_token[127.0.0.1]",
    { policy_upgrade_and_runtime::auth_runtime_test_loopback_needs_no_token_127_0_0_1_1464d4() }
);
source_test!(
    auth_runtime_test_loopback_needs_no_token_localhost_ddd46c,
    "tests/test_auth_runtime.py::test_loopback_needs_no_token[localhost]",
    { policy_upgrade_and_runtime::auth_runtime_test_loopback_needs_no_token_localhost_ddd46c() }
);
source_test!(
    auth_runtime_test_loopback_needs_no_token_1_e50df1,
    "tests/test_auth_runtime.py::test_loopback_needs_no_token[::1]",
    { policy_upgrade_and_runtime::auth_runtime_test_loopback_needs_no_token_1_e50df1() }
);
source_test!(
    auth_runtime_test_a_non_loopback_bind_is_allowed_once_a_token_exists,
    "tests/test_auth_runtime.py::test_a_non_loopback_bind_is_allowed_once_a_token_exists",
    {
        policy_upgrade_and_runtime::auth_runtime_test_a_non_loopback_bind_is_allowed_once_a_token_exists()
    }
);
source_test!(
    auth_runtime_test_the_env_token_also_satisfies_the_bind_check,
    "tests/test_auth_runtime.py::test_the_env_token_also_satisfies_the_bind_check",
    { policy_upgrade_and_runtime::auth_runtime_test_the_env_token_also_satisfies_the_bind_check() }
);
source_test!(
    auth_runtime_test_the_override_exists_but_has_to_be_asked_for,
    "tests/test_auth_runtime.py::test_the_override_exists_but_has_to_be_asked_for",
    { policy_upgrade_and_runtime::auth_runtime_test_the_override_exists_but_has_to_be_asked_for() }
);
