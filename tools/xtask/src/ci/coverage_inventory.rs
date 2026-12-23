//! Frozen source identities and actual native execution evidence. A maintained
//! name must be declared, applicable on its reviewed platform, and reported ok.
use super::{Result, decode, fail, sha};
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Component, Path, PathBuf},
    rc::Rc,
};
use syn::{
    Attribute, Expr, Item, Lit, LitStr, Meta, Token,
    parse::{Parse, ParseStream, Parser},
    punctuated::Punctuated,
};

mod scanner;
mod validate;
pub use validate::{
    validate, validate_documents, validate_expected_output, validate_native_output,
    validate_selected_output, validate_target_output,
};
const SOURCE_COMMIT: &str = "3bf1d839fd33e42a10b982bd8607a7052ea7c4cd";
const SOURCE_IDS_SHA: &str = "cc5729186a0a8c9355ddbe12d69894bb5a425b12573a9ba948a14c4419f9872d";
const NATIVE_NAMES_SHA: &str = "9c27715f4a6b62f72bfbd37b310b1abc82567548fc51b424bd07b630010e297c";
const LIVE: &str = "selected_sdk_opens_real_persistent_context_in_native_owned_tree";
const ALL: u8 = 7;
const MAPS: &[&str] = &[
    "source-acceptance-test-map.json",
    "source-browser-test-map.json",
    "source-ci-test-map.json",
    "source-cloak-test-map.json",
    "source-contracts-test-map.json",
    "source-domain-test-map.json",
    "source-http-test-map.json",
    "source-network-test-map.json",
    "source-ownership-test-map.json",
    "source-performance-test-map.json",
    "source-storage-test-map.json",
    "source-vault-test-map.json",
];
// These eight existing native cfgs are part of the reviewed original inventory.
// They may not be widened/narrowed by changing a map or a current #[cfg].
const NATIVE_PLATFORM_POLICY: &[(&str, u8)] = &[
    (
        "job_spawn::tests::cancelled_handoff_settles_actual_supervisor_and_command",
        1,
    ),
    (
        "ownership::tree::tests::malformed_group_observations_match_original_without_releasing_claims",
        1,
    ),
    (
        "imported_attributes_match_original_without_replacing_destination_metadata",
        1,
    ),
    (
        "direct_copy_access_times_match_original_without_changing_copytree_snapshots",
        1,
    ),
    (
        "fifo_import_matches_original_refusal_continuation_and_retry",
        3,
    ),
    (
        "copytree_errors::new_subtree_errors_match_original_continuation_summaries_and_retry",
        3,
    ),
    (
        "profile_count::advisory_profile_count_matches_original_when_destination_scan_is_denied",
        3,
    ),
    (
        "ownership::update_admission_tests::linked_update_parent_or_work_directory_never_becomes_an_admission_path",
        3,
    ),
];
// The294-name baseline was collected on Linux. These five original macOS-only
// tests also exist verbatim in the immutable3bf checkpoint (job_supervisor.rs
// and ownership/macos_tests.rs); preserving platforms must preserve their IDs.
// They are original platform cases, not supplementary tests added by the port.
const ORIGINAL_MACOS_NATIVE: &[&str] = &[
    "job_supervisor::tests::unsupported_detach_refuses_before_files_or_processes",
    "ownership::macos::tests::macos_birth_identity_refuses_malformed_records_and_reused_tokens",
    "ownership::macos::tests::macos_group_growth_is_bounded_and_never_calls_truncation_empty",
    "ownership::macos::tests::macos_public_group_observation_retains_every_uncertain_claim",
    "ownership::macos::tests::macos_public_identity_distinguishes_absence_from_observation_failure",
];
const SOURCE_PLATFORM_POLICY: &[(&str, u8)] = &[
    (
        "tests/test_owned_tree.py::test_a_group_of_corpses_is_not_a_running_browser",
        3,
    ),
    (
        "tests/test_owned_tree.py::test_a_job_that_could_not_be_identified_refuses_to_stop",
        3,
    ),
    (
        "tests/test_owned_tree.py::test_every_kernel32_call_is_bound_and_the_library_is_one_object",
        4,
    ),
    (
        "tests/test_owned_tree.py::test_the_tree_is_not_the_engines_own_process_group",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_bad_stat_text_is_unknown_not_a_zombie",
        1,
    ),
    (
        "tests/test_posix_observation_errors.py::test_darwin_denied_probe_requires_complete_zombie_aware_observation[darwin-1-0--True-1]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_darwin_denied_probe_requires_complete_zombie_aware_observation[darwin-1-0-123 ? 123\\n-True-1]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_darwin_denied_probe_requires_complete_zombie_aware_observation[darwin-1-0-123 R<s 123\\n-True-1]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_darwin_denied_probe_requires_complete_zombie_aware_observation[darwin-1-0-123 Z 123\\n123 S 456\\n-True-1]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_darwin_denied_probe_requires_complete_zombie_aware_observation[darwin-1-0-123 Z 123\\n987 S 987\\n-False-1]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_darwin_denied_probe_requires_complete_zombie_aware_observation[darwin-1-0-123 Z+ 123\\n123 Z 456\\n-False-1]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_darwin_denied_probe_requires_complete_zombie_aware_observation[darwin-1-0-malformed\\n-True-1]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_darwin_denied_probe_requires_complete_zombie_aware_observation[darwin-1-1-987 S 987\\n-True-1]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_darwin_denied_probe_requires_complete_zombie_aware_observation[darwin-1-None--True-1]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_darwin_denied_probe_requires_complete_zombie_aware_observation[darwin-3-0-123 S 123\\n-False-0]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_darwin_denied_probe_requires_complete_zombie_aware_observation[darwin-5-0-123 Z 123\\n-True-0]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_darwin_denied_probe_requires_complete_zombie_aware_observation[linux-1-0-123 Z 123\\n-True-0]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_delivered_group_signal_is_recorded_without_changing_ownership",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_disappearing_procfs_entry_is_not_an_observation_error",
        1,
    ),
    (
        "tests/test_posix_observation_errors.py::test_end_tree_cannot_report_a_live_child_stopped_from_failed_observation",
        1,
    ),
    (
        "tests/test_posix_observation_errors.py::test_failed_probe_invalidates_a_previous_live_process_sample",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_healthy_running_and_reaped_child_controls",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_ignored_pid_is_excluded_before_its_stat_is_read",
        1,
    ),
    (
        "tests/test_posix_observation_errors.py::test_probe_disappearance_and_permission_controls[13-True]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_probe_disappearance_and_permission_controls[3-False]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_process_table_listing_failure_is_unknown",
        1,
    ),
    (
        "tests/test_posix_observation_errors.py::test_ps_failed_query_diagnostic_never_emits_raw_output",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_ps_failure_diagnostic_is_bounded_numeric_and_does_not_query_again",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_ps_fallback_checks_exit_and_row_integrity[0--True]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_ps_fallback_checks_exit_and_row_integrity[0-123 S 0\\n-True]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_ps_fallback_checks_exit_and_row_integrity[0-123 S 123\\n-True]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_ps_fallback_checks_exit_and_row_integrity[0-123 Z 123\\n-False]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_ps_fallback_checks_exit_and_row_integrity[0-123 Z+ 123\\n-False]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_ps_fallback_checks_exit_and_row_integrity[0-987 S 987\\n-False]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_ps_fallback_checks_exit_and_row_integrity[0-invalid-row\\n-True]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_ps_fallback_checks_exit_and_row_integrity[1-123 S 123\\n-True]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_real_running_child_is_not_declared_gone_when_its_stat_is_unreadable[13]",
        1,
    ),
    (
        "tests/test_posix_observation_errors.py::test_real_running_child_is_not_declared_gone_when_its_stat_is_unreadable[5]",
        1,
    ),
    (
        "tests/test_posix_observation_errors.py::test_signal_refusal_diagnostic_reuses_the_attempt_without_extra_queries[1-signal_errno=1]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_signal_refusal_diagnostic_reuses_the_attempt_without_extra_queries[3-signal_errno=3]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_signal_refusal_diagnostic_reuses_the_attempt_without_extra_queries[identity-ownership_mismatch]",
        3,
    ),
    (
        "tests/test_posix_observation_errors.py::test_signal_refusal_diagnostic_reuses_the_attempt_without_extra_queries[own-group-caller_group]",
        3,
    ),
    (
        "tests/test_session_ownership.py::test_a_child_that_cannot_be_put_in_its_job_is_stopped",
        4,
    ),
    (
        "tests/test_session_ownership.py::test_a_launcher_that_never_led_a_group_still_owns_its_browser",
        3,
    ),
    (
        "tests/test_session_ownership.py::test_a_session_that_cannot_be_owned_is_not_spawned",
        4,
    ),
    (
        "tests/test_session_ownership.py::test_a_tree_that_cannot_be_taken_leaves_the_host_where_it_was",
        3,
    ),
    (
        "tests/test_session_ownership.py::test_stop_reports_a_session_whose_launcher_is_gone",
        3,
    ),
    (
        "tests/test_session_tree_mandatory.py::test_a_driver_that_cannot_be_put_in_a_job_is_stopped",
        4,
    ),
    (
        "tests/test_session_tree_mandatory.py::test_a_job_that_cannot_be_created_refuses_before_anything_starts",
        4,
    ),
    (
        "tests/test_shell_death_cleanup.py::test_a_killed_shell_closes_the_browsers_the_engine_launched",
        3,
    ),
];

#[derive(Clone, Debug)]
struct Case {
    mask: u8,
}
#[derive(Clone, Debug)]
pub struct Inventory {
    targets: BTreeMap<(String, String), BTreeMap<String, Case>>,
}
fn crate_key(name: &str) -> Result<&'static str> {
    match name {
        "engine-rust" | "numera-core" | "numera_core" => Ok("engine-rust"),
        "tools/xtask" | "numera-xtask" | "numera_xtask" => Ok("tools/xtask"),
        _ => fail("Unknown maintained test crate"),
    }
}
fn platform_bit(platform: &str) -> Result<u8> {
    match platform {
        "linux" => Ok(1),
        "macos" | "darwin" => Ok(2),
        "windows" | "win32" => Ok(4),
        _ => fail("Unknown maintained test platform"),
    }
}
impl Inventory {
    pub fn applicable(&self, crate_name: &str, target: &str, platform: &str) -> Result<bool> {
        let bit = platform_bit(platform)?;
        let rows = self
            .targets
            .get(&(crate_key(crate_name)?.into(), target.into()))
            .ok_or("Unknown maintained test target")?;
        Ok(rows.values().any(|case| case.mask & bit != 0))
    }
    pub fn expected(
        &self,
        crate_name: &str,
        target: &str,
        platform: &str,
    ) -> Result<BTreeSet<String>> {
        let bit = platform_bit(platform)?;
        let target = if crate_key(crate_name)? == "engine-rust" && target == "numera_core" {
            "lib"
        } else {
            target
        };
        let rows = self
            .targets
            .get(&(crate_key(crate_name)?.into(), target.into()))
            .ok_or("Unknown maintained test target")?;
        let names = rows
            .iter()
            .filter(|(_, case)| case.mask & bit != 0)
            .map(|(name, _)| name.clone())
            .collect::<BTreeSet<_>>();
        if names.is_empty() {
            return fail(
                "Test target has no applicable maintained cases; do not execute a zero-case target",
            );
        }
        Ok(names)
    }
    pub fn native_expected(&self, platform: &str) -> Result<BTreeSet<String>> {
        let bit = platform_bit(platform)?;
        let mut names = BTreeSet::new();
        for ((crate_name, target), rows) in &self.targets {
            if crate_name != "engine-rust" || target == "browser_adapter_live" {
                continue;
            }
            for (name, case) in rows {
                if case.mask & bit != 0 && !names.insert(name.clone()) {
                    return fail("Full native report contains ambiguous cross-target names");
                }
            }
        }
        if names.is_empty() {
            return fail("Native case inventory is empty");
        }
        Ok(names)
    }
}
fn strings(value: &Value) -> Result<Vec<String>> {
    value
        .as_array()
        .ok_or("Frozen names are not an array")?
        .iter()
        .map(|v| {
            v.as_str()
                .map(str::to_owned)
                .ok_or_else(|| std::io::Error::other("Frozen name is not text").into())
        })
        .collect()
}
fn frozen(baseline: &Value) -> Result<(BTreeSet<String>, BTreeSet<String>)> {
    let source = strings(&baseline["source_test_cases"]["python"])?;
    let native = strings(&baseline["native_reported_test_names"])?;
    if baseline["source_commit"] != SOURCE_COMMIT
        || source.len() != 3418
        || native.len() != 294
        || baseline["native_reported_test_count"] != 294
        || sha(source.join("\n").as_bytes()) != SOURCE_IDS_SHA
        || sha(native.join("\n").as_bytes()) != NATIVE_NAMES_SHA
    {
        return fail("Frozen3418 source /294 native identity inventory differs");
    }
    let source_set = source.into_iter().collect::<BTreeSet<_>>();
    let mut native_set = native.into_iter().collect::<BTreeSet<_>>();
    if source_set.len() != 3418 || native_set.len() != 294 {
        return fail("Frozen identity inventory contains duplicates");
    }
    for name in ORIGINAL_MACOS_NATIVE {
        if !native_set.insert((*name).to_owned()) {
            return fail("Original macOS identity duplicates the Linux native baseline");
        }
    }
    Ok((source_set, native_set))
}
fn source_mask(id: &str) -> u8 {
    SOURCE_PLATFORM_POLICY
        .iter()
        .find(|(name, _)| *name == id)
        .map_or(ALL, |(_, mask)| *mask)
}
fn native_mask(name: &str) -> u8 {
    if ORIGINAL_MACOS_NATIVE.contains(&name) {
        return 2;
    }
    NATIVE_PLATFORM_POLICY
        .iter()
        .find(|(id, _)| *id == name)
        .map_or(ALL, |(_, mask)| *mask)
}
fn safe_file(root: &Path, relative: &str) -> Result<PathBuf> {
    let path = Path::new(relative);
    if path.is_absolute()
        || !path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
        || path.extension().is_none_or(|s| s != "rs")
    {
        return fail("Mapped Rust source path is unsafe");
    }
    let path = root.join(path);
    if fs::symlink_metadata(&path)?.file_type().is_symlink()
        || !path.is_file()
        || !path.canonicalize()?.starts_with(root.canonicalize()?)
    {
        return fail("Mapped Rust source is linked, missing, or outside the repository");
    }
    Ok(path)
}
fn source_target(file: &str) -> Result<(String, String)> {
    let prefix = if file.starts_with("engine-rust/tests/") {
        "engine-rust"
    } else if file.starts_with("tools/xtask/tests/") {
        "tools/xtask"
    } else {
        return fail("Source-case test is outside a maintained integration target");
    };
    let tail = file
        .strip_prefix(&format!("{prefix}/tests/"))
        .ok_or("Test path prefix is invalid")?;
    let target = tail
        .split('/')
        .next()
        .ok_or("Test target missing")?
        .trim_end_matches(".rs");
    if !target.starts_with("source_") {
        return fail("Original source case is mapped to a broad legacy target");
    }
    Ok((prefix.into(), target.into()))
}
