use super::*;
use ci::compiler as phase;
use numera_core::ownership::{
    capture,
    capture_units::Units,
    file_stat::{self, Stat},
};
use std::{
    fs::File,
    io::{Read, Write},
    process::Command,
    time::Duration,
};
#[path = "compiler/cache.rs"]
mod cache;
#[path = "compiler/proof.rs"]
mod proof;
#[path = "compiler/stream.rs"]
mod stream;

fn trace(root: &Path, path: &Path) -> Value {
    json!({"reason":"compiler-message","manifest_path":root.join("engine-rust/Cargo.toml"),"target":{"name":"numera_core","kind":["lib"]},"message":{"level":"INFO","target":phase::TARGET,"fields":{"message":format!("preparing rlib to {}",serde_json::to_string(&path.to_string_lossy()).expect("pathJSON"))}}})
}
fn artifact(root: &Path, path: &Path, fresh: bool) -> Value {
    json!({"reason":"compiler-artifact","manifest_path":root.join("engine-rust/Cargo.toml"),"target":{"name":"numera_core","kind":["lib"]},"profile":{"test":false},"fresh":fresh,"filenames":[path]})
}
fn fixture(root: &Path) -> ci::Result<(PathBuf, Vec<u8>, Vec<u8>)> {
    let directory = root.join("engine-rust/target/debug/.fingerprint/numera-core-0123456789abcdef");
    fs::create_dir_all(&directory)?;
    let diagnostic = b"{\"message\":\"required diagnostic\",\"level\":\"warning\"}\r\n".to_vec();
    let mut raw = serde_json::to_vec(&trace(root, &root.join("private.rlib"))["message"])?;
    raw.push(b'\n');
    let mut all = diagnostic.clone();
    all.extend(&raw);
    let output = directory.join("output-lib-numera_core");
    fs::write(&output, &all)?;
    Ok((output, diagnostic, all))
}
fn event(scope: &phase::Scope, value: &Value) -> TestResult {
    scope.line(&serde_json::to_string(value)?);
    Ok(())
}

pub(super) fn console_free_fixture(temp: &Temp) -> ci::Result<Option<PathBuf>> {
    #[cfg(windows)]
    {
        // A hidden Win32 console can leave conhost in the Job after a short
        // fixture exits. A GUI launcher starts the real fixture without one.
        let source = temp.write(
            "console-free-fixture.rs",
            include_bytes!("console_free_fixture.rs"),
        )?;
        let binary = temp.0.join("console-free-fixture.exe");
        let compiled = ci::capture(
            Command::new("rustc")
                .arg("--edition=2024")
                .arg(&source)
                .arg("-o")
                .arg(&binary),
            Duration::from_secs(30),
            Duration::from_secs(30),
            65536,
        )?;
        assert_eq!(
            compiled.exit,
            0,
            "{}",
            String::from_utf8_lossy(&compiled.stderr)
        );
        Ok(Some(binary))
    }
    #[cfg(not(windows))]
    {
        let _ = temp;
        Ok(None)
    }
}

pub(super) fn fixture_command(executable: &Path, launcher: Option<&Path>) -> Command {
    if let Some(launcher) = launcher {
        let mut command = Command::new(launcher);
        command.arg(executable);
        command
    } else {
        Command::new(executable)
    }
}

// Generated individually reported source cases follow.
source_test!(
    c000_phase_projection_requires_one_matching_archive_and_artifact,
    "tests/test_native_history_phase.py::test_phase_projection_requires_one_matching_archive_and_artifact[None]",
    { stream::projection("None") }
);
source_test!(
    c001_phase_projection_requires_one_matching_archive_and_artifact,
    "tests/test_native_history_phase.py::test_phase_projection_requires_one_matching_archive_and_artifact[missing]",
    { stream::projection("missing") }
);
source_test!(
    c002_phase_projection_requires_one_matching_archive_and_artifact,
    "tests/test_native_history_phase.py::test_phase_projection_requires_one_matching_archive_and_artifact[duplicate]",
    { stream::projection("duplicate") }
);
source_test!(
    c003_phase_projection_requires_one_matching_archive_and_artifact,
    "tests/test_native_history_phase.py::test_phase_projection_requires_one_matching_archive_and_artifact[malformed]",
    { stream::projection("malformed") }
);
source_test!(
    c004_phase_projection_requires_one_matching_archive_and_artifact,
    "tests/test_native_history_phase.py::test_phase_projection_requires_one_matching_archive_and_artifact[foreign]",
    { stream::projection("foreign") }
);
source_test!(
    c005_phase_projection_requires_one_matching_archive_and_artifact,
    "tests/test_native_history_phase.py::test_phase_projection_requires_one_matching_archive_and_artifact[wrong-file]",
    { stream::projection("wrong-file") }
);
source_test!(
    c006_phase_projection_requires_one_matching_archive_and_artifact,
    "tests/test_native_history_phase.py::test_phase_projection_requires_one_matching_archive_and_artifact[reordered]",
    { stream::projection("reordered") }
);
source_test!(
    c007_phase_projection_requires_one_matching_archive_and_artifact,
    "tests/test_native_history_phase.py::test_phase_projection_requires_one_matching_archive_and_artifact[unfinished]",
    { stream::projection("unfinished") }
);
source_test!(
    c008_phase_projection_requires_one_matching_archive_and_artifact,
    "tests/test_native_history_phase.py::test_phase_projection_requires_one_matching_archive_and_artifact[fresh]",
    { stream::projection("fresh") }
);
source_test!(
    c000_malformed_json_never_reaches_handlers,
    "tests/test_native_history_phase.py::test_malformed_json_never_reaches_handlers[None]",
    { stream::malformed(Value::Null) }
);
source_test!(
    c001_malformed_json_never_reaches_handlers,
    "tests/test_native_history_phase.py::test_malformed_json_never_reaches_handlers[payload1]",
    { stream::malformed(json!([])) }
);
source_test!(
    c002_malformed_json_never_reaches_handlers,
    "tests/test_native_history_phase.py::test_malformed_json_never_reaches_handlers[private text]",
    { stream::malformed(json!("private text")) }
);
source_test!(
    c003_malformed_json_never_reaches_handlers,
    "tests/test_native_history_phase.py::test_malformed_json_never_reaches_handlers[payload3]",
    { stream::malformed(json!({"fields": null})) }
);
source_test!(
    c004_malformed_json_never_reaches_handlers,
    "tests/test_native_history_phase.py::test_malformed_json_never_reaches_handlers[payload4]",
    { stream::malformed(json!({"reason": "build-finished", "success": "private"})) }
);
source_test!(
    c005_malformed_json_never_reaches_handlers,
    "tests/test_native_history_phase.py::test_malformed_json_never_reaches_handlers[payload5]",
    {
        stream::malformed(
            json!({"target": "rustc_codegen_ssa::back::link", "fields": {"message": []}}),
        )
    }
);
source_test!(
    c000_scoped_environment_and_logger_restore_after_success_or_failure,
    "tests/test_native_history_phase.py::test_scoped_environment_and_logger_restore_after_success_or_failure[False-False]",
    { stream::scoped(false, false) }
);
source_test!(
    c001_scoped_environment_and_logger_restore_after_success_or_failure,
    "tests/test_native_history_phase.py::test_scoped_environment_and_logger_restore_after_success_or_failure[False-True]",
    { stream::scoped(true, false) }
);
source_test!(
    c002_scoped_environment_and_logger_restore_after_success_or_failure,
    "tests/test_native_history_phase.py::test_scoped_environment_and_logger_restore_after_success_or_failure[True-False]",
    { stream::scoped(false, true) }
);
source_test!(
    c003_scoped_environment_and_logger_restore_after_success_or_failure,
    "tests/test_native_history_phase.py::test_scoped_environment_and_logger_restore_after_success_or_failure[True-True]",
    { stream::scoped(true, true) }
);
source_test!(
    c000_public_proof_preserves_assertions_source_and_diagnostic_scope,
    "tests/test_native_history_phase.py::test_public_proof_preserves_assertions_source_and_diagnostic_scope[False-win32]",
    { proof::proof("win32", false, false) }
);
source_test!(
    c001_public_proof_preserves_assertions_source_and_diagnostic_scope,
    "tests/test_native_history_phase.py::test_public_proof_preserves_assertions_source_and_diagnostic_scope[False-linux]",
    { proof::proof("linux", false, false) }
);
source_test!(
    c002_public_proof_preserves_assertions_source_and_diagnostic_scope,
    "tests/test_native_history_phase.py::test_public_proof_preserves_assertions_source_and_diagnostic_scope[True-win32]",
    { proof::proof("win32", true, false) }
);
source_test!(
    c003_public_proof_preserves_assertions_source_and_diagnostic_scope,
    "tests/test_native_history_phase.py::test_public_proof_preserves_assertions_source_and_diagnostic_scope[True-linux]",
    { proof::proof("linux", true, false) }
);
source_test!(
    c000_generated_compiler_cache_preserves_diagnostics_and_refuses_uncertainty,
    "tests/test_native_history_phase.py::test_generated_compiler_cache_preserves_diagnostics_and_refuses_uncertainty[None]",
    { cache::cache("None") }
);
source_test!(
    c001_generated_compiler_cache_preserves_diagnostics_and_refuses_uncertainty,
    "tests/test_native_history_phase.py::test_generated_compiler_cache_preserves_diagnostics_and_refuses_uncertainty[malformed]",
    { cache::cache("malformed") }
);
source_test!(
    c002_generated_compiler_cache_preserves_diagnostics_and_refuses_uncertainty,
    "tests/test_native_history_phase.py::test_generated_compiler_cache_preserves_diagnostics_and_refuses_uncertainty[oversized]",
    { cache::cache("oversized") }
);
source_test!(
    c003_generated_compiler_cache_preserves_diagnostics_and_refuses_uncertainty,
    "tests/test_native_history_phase.py::test_generated_compiler_cache_preserves_diagnostics_and_refuses_uncertainty[linked]",
    { cache::cache("linked") }
);
source_test!(
    c004_generated_compiler_cache_preserves_diagnostics_and_refuses_uncertainty,
    "tests/test_native_history_phase.py::test_generated_compiler_cache_preserves_diagnostics_and_refuses_uncertainty[cleanup-error]",
    { cache::cache("cleanup-error") }
);
source_test!(
    c000_large_cached_trace_only_removes_the_exact_scoped_info,
    "tests/test_native_history_phase.py::test_large_cached_trace_only_removes_the_exact_scoped_info[scoped]",
    { cache::large("scoped") }
);
source_test!(
    c001_large_cached_trace_only_removes_the_exact_scoped_info,
    "tests/test_native_history_phase.py::test_large_cached_trace_only_removes_the_exact_scoped_info[warning]",
    { cache::large("warning") }
);
source_test!(
    c002_large_cached_trace_only_removes_the_exact_scoped_info,
    "tests/test_native_history_phase.py::test_large_cached_trace_only_removes_the_exact_scoped_info[foreign]",
    { cache::large("foreign") }
);
source_test!(
    c003_large_cached_trace_only_removes_the_exact_scoped_info,
    "tests/test_native_history_phase.py::test_large_cached_trace_only_removes_the_exact_scoped_info[malformed]",
    { cache::large("malformed") }
);
source_test!(
    c000_cache_cleanup_keeps_original_proof_error,
    "tests/test_native_history_phase.py::test_cache_cleanup_keeps_original_proof_error[os-codes0-expected0-False]",
    { cache::cleanup(false, "os", json!([13, 5]), json!([13, 5])) }
);
source_test!(
    c001_cache_cleanup_keeps_original_proof_error,
    "tests/test_native_history_phase.py::test_cache_cleanup_keeps_original_proof_error[os-codes0-expected0-True]",
    { cache::cleanup(true, "os", json!([13, 5]), json!([13, 5])) }
);
source_test!(
    c002_cache_cleanup_keeps_original_proof_error,
    "tests/test_native_history_phase.py::test_cache_cleanup_keeps_original_proof_error[os-codes1-expected1-False]",
    { cache::cleanup(false, "os", json!([-1, 4294967296_u64]), json!([0, 0])) }
);
source_test!(
    c003_cache_cleanup_keeps_original_proof_error,
    "tests/test_native_history_phase.py::test_cache_cleanup_keeps_original_proof_error[os-codes1-expected1-True]",
    { cache::cleanup(true, "os", json!([-1, 4294967296_u64]), json!([0, 0])) }
);
source_test!(
    c004_cache_cleanup_keeps_original_proof_error,
    "tests/test_native_history_phase.py::test_cache_cleanup_keeps_original_proof_error[os-codes2-expected2-False]",
    { cache::cleanup(false, "os", json!([true, "private code"]), json!([0, 0])) }
);
source_test!(
    c005_cache_cleanup_keeps_original_proof_error,
    "tests/test_native_history_phase.py::test_cache_cleanup_keeps_original_proof_error[os-codes2-expected2-True]",
    { cache::cleanup(true, "os", json!([true, "private code"]), json!([0, 0])) }
);
source_test!(
    c006_cache_cleanup_keeps_original_proof_error,
    "tests/test_native_history_phase.py::test_cache_cleanup_keeps_original_proof_error[os-codes3-expected3-False]",
    { cache::cleanup(false, "os", json!([null, null]), json!([0, 0])) }
);
source_test!(
    c007_cache_cleanup_keeps_original_proof_error,
    "tests/test_native_history_phase.py::test_cache_cleanup_keeps_original_proof_error[os-codes3-expected3-True]",
    { cache::cleanup(true, "os", json!([null, null]), json!([0, 0])) }
);
source_test!(
    c008_cache_cleanup_keeps_original_proof_error,
    "tests/test_native_history_phase.py::test_cache_cleanup_keeps_original_proof_error[os-codes4-expected4-False]",
    {
        cache::cleanup(
            false,
            "os",
            json!([4294967295_u64, 4294967295_u64]),
            json!([4294967295_u64, 4294967295_u64]),
        )
    }
);
source_test!(
    c009_cache_cleanup_keeps_original_proof_error,
    "tests/test_native_history_phase.py::test_cache_cleanup_keeps_original_proof_error[os-codes4-expected4-True]",
    {
        cache::cleanup(
            true,
            "os",
            json!([4294967295_u64, 4294967295_u64]),
            json!([4294967295_u64, 4294967295_u64]),
        )
    }
);
source_test!(
    c010_cache_cleanup_keeps_original_proof_error,
    "tests/test_native_history_phase.py::test_cache_cleanup_keeps_original_proof_error[encoding-codes5-expected5-False]",
    { cache::cleanup(false, "encoding", json!([0, 0]), json!([0, 0])) }
);
source_test!(
    c011_cache_cleanup_keeps_original_proof_error,
    "tests/test_native_history_phase.py::test_cache_cleanup_keeps_original_proof_error[encoding-codes5-expected5-True]",
    { cache::cleanup(true, "encoding", json!([0, 0]), json!([0, 0])) }
);
source_test!(
    c012_cache_cleanup_keeps_original_proof_error,
    "tests/test_native_history_phase.py::test_cache_cleanup_keeps_original_proof_error[validation-codes6-expected6-False]",
    { cache::cleanup(false, "validation", json!([0, 0]), json!([0, 0])) }
);
source_test!(
    c013_cache_cleanup_keeps_original_proof_error,
    "tests/test_native_history_phase.py::test_cache_cleanup_keeps_original_proof_error[validation-codes6-expected6-True]",
    { cache::cleanup(true, "validation", json!([0, 0]), json!([0, 0])) }
);
source_test!(
    c014_cache_cleanup_keeps_original_proof_error,
    "tests/test_native_history_phase.py::test_cache_cleanup_keeps_original_proof_error[recursion-codes7-expected7-False]",
    { cache::cleanup(false, "recursion", json!([0, 0]), json!([0, 0])) }
);
source_test!(
    c015_cache_cleanup_keeps_original_proof_error,
    "tests/test_native_history_phase.py::test_cache_cleanup_keeps_original_proof_error[recursion-codes7-expected7-True]",
    { cache::cleanup(true, "recursion", json!([0, 0]), json!([0, 0])) }
);
source_test!(
    c000_windows_compiler_trace_cache_never_leaves_the_hosted_job,
    "tests/test_native_history_phase.py::test_windows_compiler_trace_cache_never_leaves_the_hosted_job[None]",
    { cache::cache_policy("None") }
);
source_test!(
    c001_windows_compiler_trace_cache_never_leaves_the_hosted_job,
    "tests/test_native_history_phase.py::test_windows_compiler_trace_cache_never_leaves_the_hosted_job[missing]",
    { cache::cache_policy("missing") }
);
source_test!(
    c002_windows_compiler_trace_cache_never_leaves_the_hosted_job,
    "tests/test_native_history_phase.py::test_windows_compiler_trace_cache_never_leaves_the_hosted_job[save]",
    { cache::cache_policy("save") }
);
source_test!(
    c003_windows_compiler_trace_cache_never_leaves_the_hosted_job,
    "tests/test_native_history_phase.py::test_windows_compiler_trace_cache_never_leaves_the_hosted_job[workspace]",
    { cache::cache_policy("workspace") }
);
source_test!(
    c000_atomic_cache_filter_keeps_original_bytes_until_replacement,
    "tests/test_native_history_phase.py::test_atomic_cache_filter_keeps_original_bytes_until_replacement[None]",
    { cache::atomic("None") }
);
source_test!(
    c001_atomic_cache_filter_keeps_original_bytes_until_replacement,
    "tests/test_native_history_phase.py::test_atomic_cache_filter_keeps_original_bytes_until_replacement[write]",
    { cache::atomic("write") }
);
source_test!(
    c002_atomic_cache_filter_keeps_original_bytes_until_replacement,
    "tests/test_native_history_phase.py::test_atomic_cache_filter_keeps_original_bytes_until_replacement[flush]",
    { cache::atomic("flush") }
);
source_test!(
    c003_atomic_cache_filter_keeps_original_bytes_until_replacement,
    "tests/test_native_history_phase.py::test_atomic_cache_filter_keeps_original_bytes_until_replacement[replace]",
    { cache::atomic("replace") }
);
source_test!(
    c000_unchanged_diagnostic_cache_needs_no_write_and_is_not_reread,
    "tests/test_native_history_phase.py::test_unchanged_diagnostic_cache_needs_no_write_and_is_not_reread",
    { cache::unchanged() }
);
source_test!(
    c000_rust_debug_unicode_path_binds_to_cargo_artifact,
    "tests/test_native_history_phase.py::test_rust_debug_unicode_path_binds_to_cargo_artifact",
    { cache::unicode() }
);
source_test!(
    c000_returned_invalid_proof_takes_precedence_over_cache_cleanup,
    "tests/test_native_history_phase.py::test_returned_invalid_proof_takes_precedence_over_cache_cleanup",
    { proof::proof("win32", false, true) }
);
source_test!(
    c000_cache_identity_respects_platform_stat_contract,
    "tests/test_native_history_phase.py::test_cache_identity_respects_platform_stat_contract[None-win32]",
    { cache::stat_contract("win32", "None") }
);
source_test!(
    c001_cache_identity_respects_platform_stat_contract,
    "tests/test_native_history_phase.py::test_cache_identity_respects_platform_stat_contract[None-linux]",
    { cache::stat_contract("linux", "None") }
);
source_test!(
    c002_cache_identity_respects_platform_stat_contract,
    "tests/test_native_history_phase.py::test_cache_identity_respects_platform_stat_contract[inode-win32]",
    { cache::stat_contract("win32", "inode") }
);
source_test!(
    c003_cache_identity_respects_platform_stat_contract,
    "tests/test_native_history_phase.py::test_cache_identity_respects_platform_stat_contract[inode-linux]",
    { cache::stat_contract("linux", "inode") }
);
source_test!(
    c004_cache_identity_respects_platform_stat_contract,
    "tests/test_native_history_phase.py::test_cache_identity_respects_platform_stat_contract[change-time-win32]",
    { cache::stat_contract("win32", "change-time") }
);
source_test!(
    c005_cache_identity_respects_platform_stat_contract,
    "tests/test_native_history_phase.py::test_cache_identity_respects_platform_stat_contract[change-time-linux]",
    { cache::stat_contract("linux", "change-time") }
);
source_test!(
    c006_cache_identity_respects_platform_stat_contract,
    "tests/test_native_history_phase.py::test_cache_identity_respects_platform_stat_contract[legacy-win32]",
    { cache::stat_contract("win32", "legacy") }
);
source_test!(
    c007_cache_identity_respects_platform_stat_contract,
    "tests/test_native_history_phase.py::test_cache_identity_respects_platform_stat_contract[legacy-linux]",
    { cache::stat_contract("linux", "legacy") }
);
