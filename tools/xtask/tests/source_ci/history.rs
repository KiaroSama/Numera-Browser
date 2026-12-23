use super::*;
use numera_core::ownership::capture;
#[path = "history/caller_controls.rs"]
mod caller_controls;
#[path = "history/receipt_controls.rs"]
mod receipt_controls;
#[path = "history/verification.rs"]
mod verification;

fn key(case: &history::Case) -> (&str, &str, &str) {
    (&case.target, &case.test, &case.commit)
}
fn without_companions(case: &history::Case) -> history::Case {
    let mut case = case.clone();
    case.companions.clear();
    case
}
fn registration(damage: &str) -> TestResult {
    let mut targets = scope::targets(&root())?;
    match damage {
        "missing-relay" => targets.retain(|name| name != "relay_request_parity"),
        "missing-receipt" => targets.retain(|name| name != "ownership_receipt_parity"),
        "unmapped-target" => targets.push("unmapped_fixture".into()),
        _ => (),
    };
    verdict(scope::target_registration(&targets), damage == "None");
    Ok(())
}
source_cases!("tests/test_native_regressions.py::test_oracle_verification_requires_complete_native_target_registration",registration,[history_registration_good=>("None","None"),history_registration_relay=>("missing-relay","missing-relay"),history_registration_receipt=>("missing-receipt","missing-receipt"),history_registration_foreign=>("unmapped-target","unmapped-target")]);
source_test!(
    history_storage_coherence,
    "tests/test_native_regressions.py::test_option_reader_companions_preserve_selected_defects_and_prior_snapshots",
    {
        let registry = history::Registry::read()?;
        let storage = registry.storage();
        assert_eq!(storage.len(), registry.base.len() + 1);
        let mut grouped = 0;
        for before in &registry.base {
            let after = storage
                .iter()
                .find(|case| key(case) == key(before))
                .expect("samecase");
            assert_eq!(without_companions(after), without_companions(before));
            for (name, value) in &before.companions {
                assert_eq!(after.companions.get(name), Some(value));
            }
            let touched = before
                .files
                .keys()
                .chain(before.companions.keys())
                .collect::<BTreeSet<_>>();
            if touched
                .iter()
                .any(|name| registry.storage_sources.contains_key(*name))
            {
                grouped += 1;
                let sources = history::case_sources(after)?;
                assert!(
                    registry
                        .storage_sources
                        .keys()
                        .all(|name| sources.contains_key(name))
                );
            } else {
                assert_eq!(after, before);
            }
        }
        assert_eq!(grouped, 9);
        let added = storage.last().expect("storagecase");
        assert_eq!(
            added.test,
            "settings_errors::storage_settings_errors_match_original_lazy_reads_and_preserve_bytes"
        );
        assert_eq!(added.files, registry.storage_sources);
        assert_eq!(added.commit, registry.storage_commit);
        assert_eq!(added.symptom, "Storage settings admission differs");
        Ok(())
    }
);
source_test!(
    history_settings_coherence,
    "tests/test_native_regressions.py::test_settings_signature_companions_preserve_all_existing_proofs",
    {
        let registry = history::Registry::read()?;
        let previous = registry.storage();
        let settings = registry.settings();
        assert_eq!(settings.len(), previous.len() + 2);
        for (before, after) in previous.iter().zip(&settings) {
            assert_eq!(without_companions(before), without_companions(after));
            for (name, value) in &before.companions {
                assert_eq!(after.companions.get(name), Some(value));
            }
            let touched = before
                .files
                .keys()
                .chain(before.companions.keys())
                .collect::<BTreeSet<_>>();
            if touched.iter().any(|name| {
                registry.settings_sources.contains_key(*name)
                    || registry.storage_sources.contains_key(*name)
            }) {
                let sources = history::case_sources(after)?;
                for (name, hash) in &registry.settings_sources {
                    assert!(sources.contains_key(name));
                    if !touched.contains(name) {
                        assert_eq!(
                            sources[name],
                            history::Source {
                                commit: registry.settings_commit.clone(),
                                sha256: hash.clone()
                            }
                        );
                    }
                }
            } else {
                assert_eq!(before, after);
            }
        }
        assert_eq!(settings[settings.len() - 2].target, "cli_settings_parity");
        assert_eq!(
            settings[settings.len() - 2].files,
            registry.settings_sources
        );
        let extension = settings.last().expect("extension");
        assert_eq!(extension.target, "config_parity");
        assert_eq!(extension.commit, "b8e589f28e57e5734be2bacbd000bb11cc454ba2");
        assert_eq!(
            extension.files["engine-rust/src/storage/config.rs"],
            "2c037f3fcb63a1d210c84437a72285a371a9c1fe89d85d510fe3c649142c406f"
        );
        Ok(())
    }
);
source_test!(
    history_extension_coherence,
    "tests/test_native_regressions.py::test_extension_history_follows_settings_coherence_without_contaminating_other_proofs",
    {
        let registry = history::Registry::read()?;
        let previous = registry.settings();
        let extension = registry.extension();
        let mut corrected = 0;
        for (before, after) in previous.iter().zip(&extension) {
            if before
                .files
                .contains_key("engine-rust/src/storage/extensions.rs")
            {
                corrected += 1;
                assert_eq!(without_companions(before), without_companions(after));
                assert!(before.companions.is_empty());
                assert_eq!(after.companions.len(), 1);
                assert_eq!(
                    after.companions["engine-rust/src/http/extension_routes.rs"],
                    history::Source {
                        commit: "edca9d09805ccdc2d29735c8977a4354c71223b7".into(),
                        sha256: "d6624367937929bd0e719243925d12a94787382525c01c0717e58e916dea2ac2"
                            .into()
                    }
                );
            } else {
                assert_eq!(before, after);
            }
        }
        assert_eq!(corrected, 3);
        let cases = registry.cases()?;
        let clock_case = cases
            .iter()
            .find(|case| case.target == "profile_read_parity")
            .ok_or("Native HTTP clock fixture missing")?;
        for compile in [false, true] {
            let command = history::proof_command(&root(), clock_case, compile, "linux");
            let args = command
                .get_args()
                .map(|arg| arg.to_string_lossy().into_owned())
                .collect::<Vec<_>>();
            assert!(args.iter().any(|arg| arg == "--no-default-features"));
            assert!(
                args.windows(2)
                    .any(|args| args == ["--features", "test-support"])
            );
        }
        assert_eq!(&cases[..extension.len()], extension);
        assert_eq!(&cases[extension.len()..], registry.current);
        Ok(())
    }
);
fn selected_case(target: &str) -> ci::Result<history::Case> {
    let cases = history::Registry::read()?.cases()?;
    let selected = cases
        .into_iter()
        .filter(|case| case.target == target)
        .collect::<Vec<_>>();
    assert_eq!(selected.len(), 1);
    Ok(selected[0].clone())
}
source_test!(
    history_schedule_exact,
    "tests/test_native_regressions.py::test_schedule_history_preserves_text_failure_without_later_api_callers",
    {
        let case = selected_case("schedule_store_parity")?;
        assert_eq!(
            case.test,
            "schedule_text_admission_matches_original_without_replacing_bytes"
        );
        assert_eq!(case.symptom, "Schedule text admission differs");
        assert_eq!(case.commit, "b9d7399732c140d6141f37633486fffd90a2e30a");
        assert_eq!(
            case.files["engine-rust/src/storage/schedules.rs"],
            "749856bedd3df0be79cbd3853014fc75d24bb8b9320dcc9a09c32747ccf47527"
        );
        assert_eq!(case.companions.len(), 2);
        assert_eq!(
            case.companions["engine-rust/tests/schedule_store_parity.rs"].commit,
            "93db8f8b93d8b8e961bc548a3174da560c16c0b3"
        );
        history::case_sources(&case)?;
        Ok(())
    }
);
source_test!(
    history_pool_exact,
    "tests/test_native_regressions.py::test_pool_history_keeps_a_compatible_importer_without_replacing_the_selected_defect",
    {
        let case = selected_case("pool_parse_parity")?;
        assert_eq!(
            case.test,
            "pooled_proxy_text_boundaries_match_original_full_results"
        );
        assert_eq!(case.commit, "ef6ebe26ba183fbbd9892d077d70fdcd8f7f7c64");
        assert_eq!(
            case.files["engine-rust/src/pool.rs"],
            "5381266449dafc5eca9009fe1d900c3aed760da00a3855b8d122dc58772bb5ab"
        );
        assert_eq!(
            case.files["engine-rust/src/pool_normalize.rs"],
            "f97331c9da3246f9ad993df1cacfe80f9d59d5494fd6db4c9c8cd26b05cd17e7"
        );
        assert_eq!(
            case.companions["engine-rust/src/importers.rs"].commit,
            "4297b1f8e06f2ca0ae7617f2602bd5ed43d450d1"
        );
        assert_eq!(
            case.companions["engine-rust/src/browser/options.rs"].sha256,
            "48f97356e1d6232fa5a84ab619d8bb7f7d9fc25f6b7f7623447339f5de488263"
        );
        history::case_sources(&case)?;
        Ok(())
    }
);
source_test!(
    history_scheduler_exact,
    "tests/test_native_regressions.py::test_scheduler_row_history_requires_the_original_isolation_failure",
    {
        let cases = history::Registry::read()?.cases()?;
        let case=cases.iter().find(|case|case.test=="scheduler_rows::skipped_malformed_schedule_ids_do_not_abort_later_occurrences").expect("scheduler");
        assert_eq!(case.symptom, "Scheduler row isolation differs");
        assert_eq!(case.commit, "7d8108a31551330c34a7d183bb04335422b0bcb0");
        assert_eq!(
            case.files["engine-rust/src/http/scheduler.rs"],
            "3e0e0e7fc208acc286c5006d15d172658df9e08078192a19c7c42e62c39d4a0c"
        );
        Ok(())
    }
);
source_test!(
    history_ascii_exact,
    "tests/test_native_regressions.py::test_ascii_refusal_history_requires_the_shared_representation_failure",
    {
        let cases = history::Registry::read()?.cases()?;
        let case=cases.iter().find(|case|case.test=="ascii_refusal_representation_matches_original_without_exposing_secret_values").expect("ascii");
        assert_eq!(case.symptom, "ASCII refusal representation differs");
        assert_eq!(case.commit, "65f5dfd15f2a4b6cc7fd375e858a76b153c83862");
        assert_eq!(
            case.files["engine-rust/src/validation.rs"],
            "d505c76357437baee6a8ef76d7626f099adbf59b8f2829cd8b4dfc73c1e8d4e6"
        );
        Ok(())
    }
);
source_test!(
    history_legacy_exact,
    "tests/test_native_regressions.py::test_legacy_read_history_requires_the_existing_http_assertion",
    {
        let cases = history::Registry::read()?.cases()?;
        let case = cases
            .iter()
            .find(|case| {
                case.test
                    == "read_view::legacy_read_views_match_original_core_http_and_name_admission"
            })
            .expect("legacy");
        assert_eq!(case.symptom, "Legacy HTTP read view differs");
        assert_eq!(case.commit, "65f5dfd15f2a4b6cc7fd375e858a76b153c83862");
        assert_eq!(
            case.files["engine-rust/src/http/profile_routes.rs"],
            "9c3fcf9caf0bc6fa97ba48b62341b527fb1bc6f017e3859720a257b8d88bd202"
        );
        Ok(())
    }
);
source_test!(
    history_current_appended,
    "tests/test_native_regressions.py::test_current_caller_history_is_appended_after_compatibility_overlays",
    {
        caller_controls::caller_bridge_controls()?;
        let registry = history::Registry::read()?;
        let cases = registry.cases()?;
        let workflow = workflow::parse(&fs::read_to_string(
            root().join(".github/workflows/native-ci.yml"),
        )?)?;
        workflow::native_failure_evidence(&workflow)?;
        for lost in [
            "build/native-product/.desktop-build/tauri-build*.log",
            "engine-rust/target/cargo-timings/",
            "build/native-product/**/PROVENANCE.json",
        ] {
            let mut changed = workflow.clone();
            let artifact = changed["jobs"]["build"]["steps"]
                .as_array_mut()
                .ok_or("Build steps missing")?
                .iter_mut()
                .find(|step| step["name"] == "Preserve complete failed native packaging evidence")
                .ok_or("Product diagnostic artifact missing")?;
            artifact["with"]["path"] = artifact["with"]["path"]
                .as_str()
                .ok_or("Paths missing")?
                .lines()
                .filter(|path| *path != lost)
                .collect::<Vec<_>>()
                .join("\n")
                .into();
            assert!(workflow::native_failure_evidence(&changed).is_err());
        }
        for case in &cases {
            let command = history::proof_command(&root(), case, true, "win32");
            assert!(
                command
                    .get_envs()
                    .any(|(key, value)| key == "VSCMD_SKIP_SENDTELEMETRY"
                        && value.is_some_and(|value| value == "1"))
            );
        }
        workflow::native_functional_fixture(&workflow)?;
        let mut absent = workflow.clone();
        absent["jobs"]["functional"]["env"]["NUMERA_NATIVE_CANDIDATE"] = Value::Null;
        assert!(workflow::native_functional_fixture(&absent).is_err());
        let mut wrong = workflow.clone();
        wrong["jobs"]["functional"]["env"]["NUMERA_NATIVE_ENGINE"] =
            "numera-native-candidate".into();
        assert!(workflow::native_functional_fixture(&wrong).is_err());
        history::workflow_contract(&workflow)?;
        for (key, value) in [
            (
                "strategy",
                json!({"fail-fast":false,"matrix":{"os":["windows-latest"]}}),
            ),
            (
                "strategy",
                json!({"fail-fast":false,"matrix":{"os":["ubuntu-24.04"]}}),
            ),
            (
                "strategy",
                json!({"fail-fast":true,"matrix":{"os":["ubuntu-24.04","windows-latest"]}}),
            ),
            ("runs-on", json!("windows-latest")),
        ] {
            let mut missing = workflow.clone();
            missing["jobs"]["history"][key] = value;
            assert!(history::workflow_contract(&missing).is_err());
        }
        let mut lost = workflow.clone();
        let steps = lost["jobs"]["history"]["steps"]
            .as_array_mut()
            .ok_or("History steps missing")?;
        let artifact = steps
            .iter_mut()
            .find(|step| step["name"] == "Preserve actual historical compiler diagnostics")
            .ok_or("History artifact missing")?;
        artifact["with"]["path"] = "build/history/".into();
        assert!(history::workflow_contract(&lost).is_err());
        assert_eq!(registry.current.len(), 52);
        assert_eq!(&cases[cases.len() - 52..], registry.current);
        for case in &registry.current {
            assert!(case.companions.is_empty());
            history::case_sources(case)?;
        }
        assert_eq!(
            registry.current[31].commit,
            "1a46f71178be5c482ecad04f14666eadaa52dc0d"
        );
        assert_eq!(
            registry.current[51].commit,
            "dccccf2ad40820606b1c74f4de951cb163e0fe6a"
        );
        Ok(())
    }
);

source_cases!("tests/test_native_regressions.py::test_failure_proof_requires_the_exact_production_assertion",failure_case,[history_failure_good=>("None","None"),history_failure_exit=>("exit","exit"),history_failure_empty=>("empty","empty"),history_failure_name=>("name","name"),history_failure_symptom=>("symptom","symptom"),history_failure_summary=>("summary","summary")]);
source_cases!("tests/test_native_regressions.py::test_historical_execution_requires_the_exact_clean_hosted_source",hosted_case,[history_host_good=>("None","None"),history_host_local=>("local","local"),history_host_repository=>("repository","repository"),history_host_sha=>("sha","sha"),history_host_head=>("head","head"),history_host_dirty=>("dirty","dirty")]);
source_cases!("tests/test_native_regressions.py::test_historical_runner_restores_source_and_environment",restoration_case,[
 history_restore_model_parity_unset_good_win32=>("model_parity-None-None-win32",("model_parity",None,"None","win32")),
 history_restore_model_parity_unset_good_linux=>("model_parity-None-None-linux",("model_parity",None,"None","linux")),
 history_restore_model_parity_unset_warm_win32=>("model_parity-None-warm-win32",("model_parity",None,"warm","win32")),
 history_restore_model_parity_unset_warm_linux=>("model_parity-None-warm-linux",("model_parity",None,"warm","linux")),
 history_restore_model_parity_unset_launch_win32=>("model_parity-None-launch-win32",("model_parity",None,"launch","win32")),
 history_restore_model_parity_unset_launch_linux=>("model_parity-None-launch-linux",("model_parity",None,"launch","linux")),
 history_restore_model_parity_unset_assertion_win32=>("model_parity-None-assertion-win32",("model_parity",None,"assertion","win32")),
 history_restore_model_parity_unset_assertion_linux=>("model_parity-None-assertion-linux",("model_parity",None,"assertion","linux")),
 history_restore_model_parity_unset_integrity_win32=>("model_parity-None-integrity-win32",("model_parity",None,"integrity","win32")),
 history_restore_model_parity_unset_integrity_linux=>("model_parity-None-integrity-linux",("model_parity",None,"integrity","linux")),
 history_restore_model_parity_unset_companion_win32=>("model_parity-None-companion-win32",("model_parity",None,"companion","win32")),
 history_restore_model_parity_unset_companion_linux=>("model_parity-None-companion-linux",("model_parity",None,"companion","linux")),
 history_restore_model_parity_0_good_win32=>("model_parity-0-None-win32",("model_parity",Some("0"),"None","win32")),
 history_restore_model_parity_0_good_linux=>("model_parity-0-None-linux",("model_parity",Some("0"),"None","linux")),
 history_restore_model_parity_0_warm_win32=>("model_parity-0-warm-win32",("model_parity",Some("0"),"warm","win32")),
 history_restore_model_parity_0_warm_linux=>("model_parity-0-warm-linux",("model_parity",Some("0"),"warm","linux")),
 history_restore_model_parity_0_launch_win32=>("model_parity-0-launch-win32",("model_parity",Some("0"),"launch","win32")),
 history_restore_model_parity_0_launch_linux=>("model_parity-0-launch-linux",("model_parity",Some("0"),"launch","linux")),
 history_restore_model_parity_0_assertion_win32=>("model_parity-0-assertion-win32",("model_parity",Some("0"),"assertion","win32")),
 history_restore_model_parity_0_assertion_linux=>("model_parity-0-assertion-linux",("model_parity",Some("0"),"assertion","linux")),
 history_restore_model_parity_0_integrity_win32=>("model_parity-0-integrity-win32",("model_parity",Some("0"),"integrity","win32")),
 history_restore_model_parity_0_integrity_linux=>("model_parity-0-integrity-linux",("model_parity",Some("0"),"integrity","linux")),
 history_restore_model_parity_0_companion_win32=>("model_parity-0-companion-win32",("model_parity",Some("0"),"companion","win32")),
 history_restore_model_parity_0_companion_linux=>("model_parity-0-companion-linux",("model_parity",Some("0"),"companion","linux")),
 history_restore_model_parity_1_good_win32=>("model_parity-1-None-win32",("model_parity",Some("1"),"None","win32")),
 history_restore_model_parity_1_good_linux=>("model_parity-1-None-linux",("model_parity",Some("1"),"None","linux")),
 history_restore_model_parity_1_warm_win32=>("model_parity-1-warm-win32",("model_parity",Some("1"),"warm","win32")),
 history_restore_model_parity_1_warm_linux=>("model_parity-1-warm-linux",("model_parity",Some("1"),"warm","linux")),
 history_restore_model_parity_1_launch_win32=>("model_parity-1-launch-win32",("model_parity",Some("1"),"launch","win32")),
 history_restore_model_parity_1_launch_linux=>("model_parity-1-launch-linux",("model_parity",Some("1"),"launch","linux")),
 history_restore_model_parity_1_assertion_win32=>("model_parity-1-assertion-win32",("model_parity",Some("1"),"assertion","win32")),
 history_restore_model_parity_1_assertion_linux=>("model_parity-1-assertion-linux",("model_parity",Some("1"),"assertion","linux")),
 history_restore_model_parity_1_integrity_win32=>("model_parity-1-integrity-win32",("model_parity",Some("1"),"integrity","win32")),
 history_restore_model_parity_1_integrity_linux=>("model_parity-1-integrity-linux",("model_parity",Some("1"),"integrity","linux")),
 history_restore_model_parity_1_companion_win32=>("model_parity-1-companion-win32",("model_parity",Some("1"),"companion","win32")),
 history_restore_model_parity_1_companion_linux=>("model_parity-1-companion-linux",("model_parity",Some("1"),"companion","linux")),
 history_restore_lib_unset_good_win32=>("lib-None-None-win32",("lib",None,"None","win32")),
 history_restore_lib_unset_good_linux=>("lib-None-None-linux",("lib",None,"None","linux")),
 history_restore_lib_unset_warm_win32=>("lib-None-warm-win32",("lib",None,"warm","win32")),
 history_restore_lib_unset_warm_linux=>("lib-None-warm-linux",("lib",None,"warm","linux")),
 history_restore_lib_unset_launch_win32=>("lib-None-launch-win32",("lib",None,"launch","win32")),
 history_restore_lib_unset_launch_linux=>("lib-None-launch-linux",("lib",None,"launch","linux")),
 history_restore_lib_unset_assertion_win32=>("lib-None-assertion-win32",("lib",None,"assertion","win32")),
 history_restore_lib_unset_assertion_linux=>("lib-None-assertion-linux",("lib",None,"assertion","linux")),
 history_restore_lib_unset_integrity_win32=>("lib-None-integrity-win32",("lib",None,"integrity","win32")),
 history_restore_lib_unset_integrity_linux=>("lib-None-integrity-linux",("lib",None,"integrity","linux")),
 history_restore_lib_unset_companion_win32=>("lib-None-companion-win32",("lib",None,"companion","win32")),
 history_restore_lib_unset_companion_linux=>("lib-None-companion-linux",("lib",None,"companion","linux")),
 history_restore_lib_0_good_win32=>("lib-0-None-win32",("lib",Some("0"),"None","win32")),
 history_restore_lib_0_good_linux=>("lib-0-None-linux",("lib",Some("0"),"None","linux")),
 history_restore_lib_0_warm_win32=>("lib-0-warm-win32",("lib",Some("0"),"warm","win32")),
 history_restore_lib_0_warm_linux=>("lib-0-warm-linux",("lib",Some("0"),"warm","linux")),
 history_restore_lib_0_launch_win32=>("lib-0-launch-win32",("lib",Some("0"),"launch","win32")),
 history_restore_lib_0_launch_linux=>("lib-0-launch-linux",("lib",Some("0"),"launch","linux")),
 history_restore_lib_0_assertion_win32=>("lib-0-assertion-win32",("lib",Some("0"),"assertion","win32")),
 history_restore_lib_0_assertion_linux=>("lib-0-assertion-linux",("lib",Some("0"),"assertion","linux")),
 history_restore_lib_0_integrity_win32=>("lib-0-integrity-win32",("lib",Some("0"),"integrity","win32")),
 history_restore_lib_0_integrity_linux=>("lib-0-integrity-linux",("lib",Some("0"),"integrity","linux")),
 history_restore_lib_0_companion_win32=>("lib-0-companion-win32",("lib",Some("0"),"companion","win32")),
 history_restore_lib_0_companion_linux=>("lib-0-companion-linux",("lib",Some("0"),"companion","linux")),
 history_restore_lib_1_good_win32=>("lib-1-None-win32",("lib",Some("1"),"None","win32")),
 history_restore_lib_1_good_linux=>("lib-1-None-linux",("lib",Some("1"),"None","linux")),
 history_restore_lib_1_warm_win32=>("lib-1-warm-win32",("lib",Some("1"),"warm","win32")),
 history_restore_lib_1_warm_linux=>("lib-1-warm-linux",("lib",Some("1"),"warm","linux")),
 history_restore_lib_1_launch_win32=>("lib-1-launch-win32",("lib",Some("1"),"launch","win32")),
 history_restore_lib_1_launch_linux=>("lib-1-launch-linux",("lib",Some("1"),"launch","linux")),
 history_restore_lib_1_assertion_win32=>("lib-1-assertion-win32",("lib",Some("1"),"assertion","win32")),
 history_restore_lib_1_assertion_linux=>("lib-1-assertion-linux",("lib",Some("1"),"assertion","linux")),
 history_restore_lib_1_integrity_win32=>("lib-1-integrity-win32",("lib",Some("1"),"integrity","win32")),
 history_restore_lib_1_integrity_linux=>("lib-1-integrity-linux",("lib",Some("1"),"integrity","linux")),
 history_restore_lib_1_companion_win32=>("lib-1-companion-win32",("lib",Some("1"),"companion","win32")),
 history_restore_lib_1_companion_linux=>("lib-1-companion-linux",("lib",Some("1"),"companion","linux"))
]);

fn failure_case(damage: &str) -> TestResult {
    verification::failure(damage)
}
fn hosted_case(damage: &str) -> TestResult {
    verification::hosted(damage)
}
fn restoration_case(args: (&str, Option<&str>, &str, &str)) -> TestResult {
    verification::restoration(args)
}
