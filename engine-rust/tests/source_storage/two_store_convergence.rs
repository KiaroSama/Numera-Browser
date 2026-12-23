use super::*;
#[path = "two_store_convergence/reconcile_and_conflicts.rs"]
mod reconcile_and_conflicts;
#[path = "two_store_convergence/sync_clear_and_bulk.rs"]
mod sync_clear_and_bulk;

source_test!(
    a_dashboard_only_profile_is_listed,
    "tests/test_two_store_convergence.py::test_a_dashboard_only_profile_is_listed",
    { reconcile_and_conflicts::a_dashboard_only_profile_is_listed() }
);
source_test!(
    an_engine_only_profile_is_still_listed,
    "tests/test_two_store_convergence.py::test_an_engine_only_profile_is_still_listed",
    { reconcile_and_conflicts::an_engine_only_profile_is_still_listed() }
);
source_test!(
    a_dashboard_only_profile_resolves_with_its_secret_readable,
    "tests/test_two_store_convergence.py::test_a_dashboard_only_profile_resolves_with_its_secret_readable",
    { reconcile_and_conflicts::a_dashboard_only_profile_resolves_with_its_secret_readable() }
);
source_test!(
    a_name_disagreement_converges_on_the_dashboard,
    "tests/test_two_store_convergence.py::test_a_name_disagreement_converges_on_the_dashboard",
    { reconcile_and_conflicts::a_name_disagreement_converges_on_the_dashboard() }
);
source_test!(
    a_shared_field_disagreement_converges_too,
    "tests/test_two_store_convergence.py::test_a_shared_field_disagreement_converges_too",
    { reconcile_and_conflicts::a_shared_field_disagreement_converges_too() }
);
source_test!(
    a_healthy_profile_is_never_rewritten_by_a_listing,
    "tests/test_two_store_convergence.py::test_a_healthy_profile_is_never_rewritten_by_a_listing",
    { reconcile_and_conflicts::a_healthy_profile_is_never_rewritten_by_a_listing() }
);
source_test!(
    a_repair_does_not_reset_a_field_only_the_engine_models,
    "tests/test_two_store_convergence.py::test_a_repair_does_not_reset_a_field_only_the_engine_models",
    { reconcile_and_conflicts::a_repair_does_not_reset_a_field_only_the_engine_models() }
);
source_test!(
    two_different_proxy_passwords_are_reported_not_resolved,
    "tests/test_two_store_convergence.py::test_two_different_proxy_passwords_are_reported_not_resolved",
    { reconcile_and_conflicts::two_different_proxy_passwords_are_reported_not_resolved() }
);
source_test!(
    a_locked_vault_keeps_both_ciphertexts_exactly,
    "tests/test_two_store_convergence.py::test_a_locked_vault_keeps_both_ciphertexts_exactly",
    { reconcile_and_conflicts::a_locked_vault_keeps_both_ciphertexts_exactly() }
);
source_test!(
    the_same_secret_encrypted_twice_is_not_a_divergence,
    "tests/test_two_store_convergence.py::test_the_same_secret_encrypted_twice_is_not_a_divergence",
    { reconcile_and_conflicts::the_same_secret_encrypted_twice_is_not_a_divergence() }
);
source_test!(
    the_api_listing_shows_the_reconciled_profile,
    "tests/test_two_store_convergence.py::test_the_api_listing_shows_the_reconciled_profile",
    { reconcile_and_conflicts::the_api_listing_shows_the_reconciled_profile() }
);
source_test!(
    a_direct_launch_is_refused_before_the_browser_starts,
    "tests/test_two_store_convergence.py::test_a_direct_launch_is_refused_before_the_browser_starts",
    { reconcile_and_conflicts::a_direct_launch_is_refused_before_the_browser_starts() }
);
source_test!(
    the_refusal_leaves_no_claim_behind,
    "tests/test_two_store_convergence.py::test_the_refusal_leaves_no_claim_behind",
    { reconcile_and_conflicts::the_refusal_leaves_no_claim_behind() }
);
source_test!(
    an_ordinary_edit_cannot_settle_the_conflict,
    "tests/test_two_store_convergence.py::test_an_ordinary_edit_cannot_settle_the_conflict",
    { reconcile_and_conflicts::an_ordinary_edit_cannot_settle_the_conflict() }
);
source_test!(
    a_dashboard_edit_cannot_settle_it_either,
    "tests/test_two_store_convergence.py::test_a_dashboard_edit_cannot_settle_it_either",
    { reconcile_and_conflicts::a_dashboard_edit_cannot_settle_it_either() }
);
source_test!(
    replacing_the_password_resolves_it,
    "tests/test_two_store_convergence.py::test_replacing_the_password_resolves_it",
    { reconcile_and_conflicts::replacing_the_password_resolves_it() }
);
source_test!(
    removing_the_proxy_resolves_it_too,
    "tests/test_two_store_convergence.py::test_removing_the_proxy_resolves_it_too",
    { reconcile_and_conflicts::removing_the_proxy_resolves_it_too() }
);
source_test!(
    a_name_lookup_never_answers_with_a_different_name,
    "tests/test_two_store_convergence.py::test_a_name_lookup_never_answers_with_a_different_name",
    { reconcile_and_conflicts::a_name_lookup_never_answers_with_a_different_name() }
);
source_test!(
    an_engine_only_profile_gets_its_twin,
    "tests/test_two_store_convergence.py::test_an_engine_only_profile_gets_its_twin",
    { sync_clear_and_bulk::an_engine_only_profile_gets_its_twin() }
);
source_test!(
    adopting_an_engine_record_keeps_its_secret_encrypted,
    "tests/test_two_store_convergence.py::test_adopting_an_engine_record_keeps_its_secret_encrypted",
    { sync_clear_and_bulk::adopting_an_engine_record_keeps_its_secret_encrypted() }
);
source_test!(
    resolving_an_engine_only_profile_repairs_it_too,
    "tests/test_two_store_convergence.py::test_resolving_an_engine_only_profile_repairs_it_too",
    { sync_clear_and_bulk::resolving_an_engine_only_profile_repairs_it_too() }
);
source_test!(
    a_secret_the_dashboard_has_lost_is_not_erased_by_an_unrelated_edit,
    "tests/test_two_store_convergence.py::test_a_secret_the_dashboard_has_lost_is_not_erased_by_an_unrelated_edit",
    { sync_clear_and_bulk::a_secret_the_dashboard_has_lost_is_not_erased_by_an_unrelated_edit() }
);
source_test!(
    a_secret_only_the_dashboard_has_is_propagated_not_refused,
    "tests/test_two_store_convergence.py::test_a_secret_only_the_dashboard_has_is_propagated_not_refused",
    { sync_clear_and_bulk::a_secret_only_the_dashboard_has_is_propagated_not_refused() }
);
source_test!(
    a_dashboard_edit_cannot_settle_a_one_sided_secret_either,
    "tests/test_two_store_convergence.py::test_a_dashboard_edit_cannot_settle_a_one_sided_secret_either",
    { sync_clear_and_bulk::a_dashboard_edit_cannot_settle_a_one_sided_secret_either() }
);
source_test!(
    a_locked_edit_leaves_each_ciphertext_exactly_as_it_found_it,
    "tests/test_two_store_convergence.py::test_a_locked_edit_leaves_each_ciphertext_exactly_as_it_found_it",
    { sync_clear_and_bulk::a_locked_edit_leaves_each_ciphertext_exactly_as_it_found_it() }
);
source_test!(
    a_password_can_be_cleared_while_the_proxy_stays,
    "tests/test_two_store_convergence.py::test_a_password_can_be_cleared_while_the_proxy_stays",
    { sync_clear_and_bulk::a_password_can_be_cleared_while_the_proxy_stays() }
);
source_test!(
    an_explicit_clear_resolves_a_real_conflict,
    "tests/test_two_store_convergence.py::test_an_explicit_clear_resolves_a_real_conflict",
    { sync_clear_and_bulk::an_explicit_clear_resolves_a_real_conflict() }
);
source_test!(
    clearing_a_password_needs_an_unlocked_vault,
    "tests/test_two_store_convergence.py::test_clearing_a_password_needs_an_unlocked_vault",
    { sync_clear_and_bulk::clearing_a_password_needs_an_unlocked_vault() }
);
source_test!(
    the_api_answers_a_divergence_with_409,
    "tests/test_two_store_convergence.py::test_the_api_answers_a_divergence_with_409",
    { sync_clear_and_bulk::the_api_answers_a_divergence_with_409() }
);
source_test!(
    the_api_answers_a_locked_clear_with_423,
    "tests/test_two_store_convergence.py::test_the_api_answers_a_locked_clear_with_423",
    { sync_clear_and_bulk::the_api_answers_a_locked_clear_with_423() }
);
source_test!(
    a_bulk_edit_cannot_settle_a_conflict_and_stays_atomic,
    "tests/test_two_store_convergence.py::test_a_bulk_edit_cannot_settle_a_conflict_and_stays_atomic",
    { sync_clear_and_bulk::a_bulk_edit_cannot_settle_a_conflict_and_stays_atomic() }
);
source_test!(
    a_locked_bulk_edit_leaves_each_ciphertext_alone,
    "tests/test_two_store_convergence.py::test_a_locked_bulk_edit_leaves_each_ciphertext_alone",
    { sync_clear_and_bulk::a_locked_bulk_edit_leaves_each_ciphertext_alone() }
);
source_test!(
    a_bulk_edit_cannot_erase_a_one_sided_secret_either,
    "tests/test_two_store_convergence.py::test_a_bulk_edit_cannot_erase_a_one_sided_secret_either",
    { sync_clear_and_bulk::a_bulk_edit_cannot_erase_a_one_sided_secret_either() }
);
source_test!(
    a_healthy_bulk_edit_still_works,
    "tests/test_two_store_convergence.py::test_a_healthy_bulk_edit_still_works",
    { sync_clear_and_bulk::a_healthy_bulk_edit_still_works() }
);
source_test!(
    either_side_of_a_conflict_can_be_chosen_explicitly,
    "tests/test_two_store_convergence.py::test_either_side_of_a_conflict_can_be_chosen_explicitly",
    { sync_clear_and_bulk::either_side_of_a_conflict_can_be_chosen_explicitly() }
);
source_test!(
    the_shape_the_dashboard_sends_preserves_the_secret,
    "tests/test_two_store_convergence.py::test_the_shape_the_dashboard_sends_preserves_the_secret",
    { sync_clear_and_bulk::the_shape_the_dashboard_sends_preserves_the_secret() }
);
source_test!(
    the_dashboards_other_proxy_edits_still_go_through,
    "tests/test_two_store_convergence.py::test_the_dashboards_other_proxy_edits_still_go_through",
    { sync_clear_and_bulk::the_dashboards_other_proxy_edits_still_go_through() }
);
source_test!(
    the_api_can_choose_a_side_too,
    "tests/test_two_store_convergence.py::test_the_api_can_choose_a_side_too",
    { sync_clear_and_bulk::the_api_can_choose_a_side_too() }
);
