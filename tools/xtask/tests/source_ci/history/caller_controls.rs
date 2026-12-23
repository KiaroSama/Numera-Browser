use super::*;

pub(super) fn caller_bridge_controls() -> TestResult {
    receipt_controls::clock_and_pool_caller_controls()?;
    receipt_controls::capture_caller_controls()?;
    receipt_controls::browser_receipt_caller_controls()?;
    options_caller_controls()?;
    let root = root();
    let cases = history::Registry::read()?.cases()?;
    let config = cases
        .iter()
        .find(|case| {
            case.test
                == "settings_instance_cache_matches_original_file_identity_and_detached_results"
        })
        .ok_or("Historical settings cache case missing")?;
    let path = "engine-rust/tests/config_parity.rs";
    let source = config
        .companions
        .get(path)
        .ok_or("Config fixture companion missing")?;
    let original = ci::git(&root, &["show", &format!("{}:{path}", source.commit)])?;
    let current = fs::read(root.join(path))?;
    let selected_before = fs::read(root.join("engine-rust/src/storage/config.rs"))?;
    let bridge =
        ci::history_compat::fixture_replacement(&root, config, path, source, &current, &original)?
            .ok_or("Native config fixture ABI bridge missing")?;
    let patches = bridge.receipt["caller_abi_patches"]
        .as_array()
        .ok_or("Fixture ABI patches absent")?;
    assert!(patches.iter().any(
        |patch| patch[0] == "store.headless_launch().map(Value::Bool)"
            && patch[1] == "Ok(Value::Bool(store.headless_launch()))"
    ));
    assert_eq!(fs::read(root.join(path))?, current);
    assert_eq!(
        fs::read(root.join("engine-rust/src/storage/config.rs"))?,
        selected_before
    );
    let repo = cases
        .iter()
        .find(|case| {
            case.test
                == "ordinary_encrypted_reads_preserve_original_bytes_and_repair_only_real_drift"
        })
        .ok_or("Repo history missing")?;
    let path = "engine-rust/src/http/profile_routes.rs";
    let before = fs::read(root.join(path))?;
    let bridges = ci::history_compat::additional_callers(&root, repo)?;
    let (_, bridge) = bridges
        .iter()
        .find(|(name, _)| name == path)
        .ok_or("HTTP caller bridge missing")?;
    assert_eq!(bridge.receipt["before_sha256"], ci::sha(&before));
    assert_eq!(bridge.receipt["after_sha256"], ci::sha(&bridge.bytes));
    assert_eq!(
        bridge.receipt["request_snapshot_caller_rollback"],
        ci::sha(&before) == "a0d5c17b5a315e2c15ff13370dd27160afb63dd5993cbcfd7f4e9b22e592da08"
    );
    assert!(!String::from_utf8_lossy(&bridge.bytes).contains("list_for_reconciliation"));
    assert_eq!(
        fs::read(root.join(path))?,
        before,
        "Caller plan mutated live product source"
    );
    let wrong = Temp::new("unknown-history-caller")?;
    wrong.write(path, &[before.as_slice(), b"\n// unreviewed"].concat())?;
    assert!(ci::history_compat::additional_callers(&wrong.0, repo).is_err());
    let selected = cases
        .iter()
        .find(|case| case.files.contains_key(path))
        .ok_or("Selected HTTP historical source missing")?;
    assert!(
        ci::history_compat::additional_callers(&root, selected)?
            .iter()
            .all(|(name, _)| name != path)
    );
    let vault = cases
        .iter()
        .find(|case| {
            case.test == "envelope_classification_matches_original_unicode_and_prefix_contracts"
        })
        .ok_or("Vault history missing")?;
    let bridges = ci::history_compat::additional_callers(&root, vault)?;
    let (_, policy) = bridges
        .iter()
        .find(|(name, _)| name == "engine-rust/src/vault/policy.rs")
        .ok_or("Vault constructor bridge missing")?;
    assert_eq!(
        policy.receipt["historical_source_path"],
        "engine-rust/src/vault/mod.rs"
    );
    assert!(!String::from_utf8_lossy(&policy.bytes).contains("VaultError::message("));
    let receipt_root = Temp::new("distinct-historical-vault-receipts")?;
    for path in [
        "engine-rust/src/vault/mod.rs",
        "engine-rust/src/vault/policy.rs",
        "engine-rust/src/vault/durability.rs",
        "engine-rust/src/ownership/update_admission.rs",
    ] {
        receipt_root.write(path, &fs::read(root.join(path))?)?;
    }
    let mut receipts = Vec::new();
    for hash in [
        "5fbf9a042308ce8405b66c8e2276372272157566cc2e420594e0aa9e1ae677fd",
        "71150ac122b5f5c26199ff9fcac4c042db5fcd403beb89f1a809dd0da925de3b",
    ] {
        let case = cases
            .iter()
            .find(|case| {
                case.files
                    .get("engine-rust/src/vault/mod.rs")
                    .is_some_and(|value| value == hash)
            })
            .ok_or("Crypto-admission historical source missing")?;
        let original = ci::git(
            &root,
            &[
                "show",
                &format!("{}:engine-rust/src/vault/mod.rs", case.commit),
            ],
        )?;
        assert_eq!(ci::sha(&original), hash);
        assert!(String::from_utf8_lossy(&original).contains("pub struct VaultError(String)"));
        let bridges = ci::history_compat::additional_callers(&root, case)?;
        assert_eq!(bridges.len(), 2);
        assert!(
            bridges
                .iter()
                .all(|(path, _)| !case.files.contains_key(path)
                    && !case.companions.contains_key(path))
        );
        assert!(
            bridges
                .iter()
                .any(|(path, bridge)| path == "engine-rust/src/vault/policy.rs"
                    && !String::from_utf8_lossy(&bridge.bytes).contains("VaultError::message("))
        );
        let mut inputs = BTreeMap::new();
        let mut swap = history::SourceSwap::prepare_with(
            &receipt_root.0,
            case,
            &mut inputs,
            |commit, name| {
                assert_eq!(name, "engine-rust/src/vault/mod.rs");
                assert_eq!(commit, case.commit);
                Ok(original.clone())
            },
        )?;
        assert_eq!(
            fs::read(receipt_root.0.join("engine-rust/src/vault/mod.rs"))?,
            original
        );
        swap.restore()?;
        let receipt = receipt_root.0.join("build/history").join(format!(
            "adaptation-{}.json",
            ci::sha(format!("{}:{}:{}", case.commit, case.target, case.test).as_bytes())
        ));
        receipts.push((receipt, hash));
    }
    assert_ne!(receipts[0].0, receipts[1].0);
    for (path, hash) in receipts {
        let saved: Value = serde_json::from_slice(&fs::read(path)?)?;
        let rows = saved.as_array().ok_or("Historical receipt rows absent")?;
        assert_eq!(rows.len(), 2);
        assert!(
            rows.iter()
                .all(|row| row["historical_source_sha256"] == hash)
        );
    }
    let recovery = cases
        .iter()
        .find(|case| case.target == "recovery_parity")
        .ok_or("Recovery historical source missing")?;
    let path = "engine-rust/src/vault/transaction.rs";
    let transaction_before = fs::read(root.join(path))?;
    let primary_before = fs::read(root.join("engine-rust/src/vault/recovery.rs"))?;
    let rotation_before = fs::read(root.join("engine-rust/src/vault/rotation_recovery.rs"))?;
    let bridges = ci::history_callers::additional(&root, recovery)?;
    assert_eq!(bridges.len(), 1);
    let (name, bridge) = &bridges[0];
    assert_eq!(name, path);
    assert!(!recovery.files.contains_key(path) && !recovery.companions.contains_key(path));
    assert_eq!(
        bridge.receipt["before_sha256"],
        ci::sha(&transaction_before)
    );
    assert_eq!(bridge.receipt["after_sha256"], ci::sha(&bridge.bytes));
    let changed = String::from_utf8_lossy(&bridge.bytes);
    assert!(!changed.contains("caused_refusal"));
    assert!(!changed.contains("super::recovery::migration_failure"));
    assert!(!changed.contains("super::recovery::rollback_failed"));
    assert!(changed.contains("Vault migration failed: {rollback}; journal retained"));
    assert!(changed.contains("Some(old_salt), Some(old_verifier)"));
    assert!(changed.contains("check_password(old_password, old_salt, old_verifier)"));
    assert_eq!(fs::read(root.join(path))?, transaction_before);
    assert_eq!(
        fs::read(root.join("engine-rust/src/vault/recovery.rs"))?,
        primary_before
    );
    assert_eq!(
        fs::read(root.join("engine-rust/src/vault/rotation_recovery.rs"))?,
        rotation_before
    );
    let wrong = Temp::new("unknown-recovery-history-caller")?;
    wrong.write(
        path,
        &[transaction_before.as_slice(), b"\n// unreviewed"].concat(),
    )?;
    assert!(ci::history_callers::additional(&wrong.0, recovery).is_err());
    let mut selected = recovery.clone();
    selected
        .files
        .insert(path.into(), ci::sha(&transaction_before));
    assert!(ci::history_callers::additional(&root, &selected).is_err());
    let tree = cases
        .iter()
        .find(|case| case.files.contains_key("engine-rust/src/ownership/tree.rs"))
        .ok_or("Original tree uncertainty history missing")?;
    let path = "engine-rust/src/ownership/session.rs";
    let current_session = fs::read(root.join(path))?;
    let primary_before = fs::read(root.join("engine-rust/src/ownership/tree.rs"))?;
    let bridges = ci::history_callers::additional(&root, tree)?;
    assert_eq!(bridges.len(), 2);
    let (name, bridge) = &bridges[0];
    assert_eq!(name, path);
    assert!(!tree.files.contains_key(path) && !tree.companions.contains_key(path));
    assert_eq!(bridge.receipt["before_sha256"], ci::sha(&current_session));
    assert_eq!(bridge.receipt["after_sha256"], ci::sha(&bridge.bytes));
    assert_eq!(
        bridge.receipt["historical_source_path"],
        "engine-rust/src/ownership/tree.rs"
    );
    let changed = String::from_utf8_lossy(&bridge.bytes);
    assert!(!changed.contains("spawn_classified") && !changed.contains("failure.settled"));
    assert!(changed.contains("OwnedTree::spawn(command)"));
    assert!(changed.contains(
        "if let Some(admission) = &mut self.admission {\n                    admission.retain();"
    ));
    let receipt_path = "engine-rust/src/ownership/unit_report.rs";
    let current_receipt = fs::read(root.join(receipt_path))?;
    let (name, bridge) = &bridges[1];
    assert_eq!(name, receipt_path);
    assert!(!tree.files.contains_key(receipt_path) && !tree.companions.contains_key(receipt_path));
    assert_eq!(bridge.receipt["before_sha256"], ci::sha(&current_receipt));
    assert_eq!(bridge.receipt["after_sha256"], ci::sha(&bridge.bytes));
    assert_eq!(bridge.receipt["selected_primary_bytes_unchanged"], true);
    assert_eq!(bridge.receipt["browser_publication_executed"], false);
    assert_eq!(
        String::from_utf8(bridge.bytes.clone())?,
        String::from_utf8(current_receipt.clone())?.replace(
            "super::tree::primary_record_empty(&owner_group)?",
            "super::tree::record_empty(&owner_group)?"
        )
    );
    assert_eq!(fs::read(root.join(receipt_path))?, current_receipt);
    assert_eq!(fs::read(root.join(path))?, current_session);
    assert_eq!(
        fs::read(root.join("engine-rust/src/ownership/tree.rs"))?,
        primary_before
    );
    let wrong = Temp::new("unknown-session-history-caller")?;
    wrong.write(
        path,
        &[current_session.as_slice(), b"\n// unreviewed"].concat(),
    )?;
    assert!(ci::history_callers::additional(&wrong.0, tree).is_err());
    let mut selected = tree.clone();
    selected
        .files
        .insert(path.into(), ci::sha(&current_session));
    assert!(ci::history_callers::additional(&root, &selected).is_err());
    let atomic = cases
        .iter()
        .find(|case| {
            case.test == "persisted_json_text_matches_original_escaping_and_platform_newlines"
        })
        .ok_or("Atomic history missing")?;
    let before = fs::read(root.join("engine-rust/src/storage/atomic.rs"))?;
    let bridges = ci::history_compat::additional_callers(&root, atomic)?;
    assert_eq!(bridges.len(), 2);
    assert!(
        bridges
            .iter()
            .all(|(name, _)| !atomic.files.contains_key(name))
    );
    assert_eq!(
        fs::read(root.join("engine-rust/src/storage/atomic.rs"))?,
        before
    );
    Ok(())
}
fn options_caller_controls() -> TestResult {
    const OPTIONS: &str = "engine-rust/src/browser/options.rs";
    const LAUNCH: &str = "engine-rust/src/browser/launch.rs";
    let root = root();
    let cases = history::Registry::read()?.cases()?;
    let case = cases
        .iter()
        .find(|case| {
            case.target == "browser_options_parity"
                && case.test == "dns_options_match_original_whitespace_and_refusals"
        })
        .ok_or("Historical DNS options case missing")?;
    assert_eq!(case.commit, "461eebcb6b580d8b399dde00e189b510c650f6f4");
    let selected = ci::git(&root, &["show", &format!("{}:{OPTIONS}", case.commit)])?;
    assert_eq!(
        ci::sha(&selected),
        "48f97356e1d6232fa5a84ab619d8bb7f7d9fc25f6b7f7623447339f5de488263"
    );
    assert_eq!(ci::sha(&selected), case.files[OPTIONS]);
    let options_before = fs::read(root.join(OPTIONS))?;
    let launch_before = fs::read(root.join(LAUNCH))?;
    let bridges = ci::history_callers::additional(&root, case)?;
    assert_eq!(bridges.len(), 1);
    let (path, bridge) = &bridges[0];
    assert_eq!(path, LAUNCH);
    assert!(!case.files.contains_key(LAUNCH) && !case.companions.contains_key(LAUNCH));
    assert_eq!(bridge.receipt["before_sha256"], ci::sha(&launch_before));
    assert_eq!(bridge.receipt["after_sha256"], ci::sha(&bridge.bytes));
    assert_eq!(
        bridge.receipt["historical_source_sha256"],
        ci::sha(&selected)
    );
    assert_eq!(bridge.receipt["historical_source_path"], OPTIONS);
    assert_eq!(bridge.receipt["selected_primary_bytes_unchanged"], true);
    assert_eq!(
        bridge.receipt["included_source_sha256"],
        "5fba6f578db2c5b5f83ec4536813399048426f0e78aa81dbcb0b605516e08400"
    );
    assert_eq!(
        bridge.receipt["included_source_sha256"],
        ci::sha(&options_before)
    );
    assert_eq!(
        String::from_utf8(bridge.bytes.clone())?,
        String::from_utf8(launch_before.clone())?
            .replace("let prepared_options = options::build_prepared(", "let prepared_options = options::build(")
            .replace("        proxy.unwrap_or(Value::Null),", "        launch.relay.or_else(|| proxy.as_ref().filter(|_| relay.is_some()).and_then(|proxy| proxy[\"server\"].as_str())),")
    );
    assert_eq!(
        ci::sha(&bridge.bytes),
        "6866db3e2ef2ba102d92c37fbaf63c4d81be6afb01f55d00b8f0a99a9004a62a"
    );
    assert_eq!(fs::read(root.join(OPTIONS))?, options_before);
    assert_eq!(fs::read(root.join(LAUNCH))?, launch_before);
    for damage in ["options", "prepared", "launch"] {
        let wrong = Temp::new("unknown-options-history-caller")?;
        let mut options = options_before.clone();
        let mut launch = launch_before.clone();
        match damage {
            "options" => options.extend_from_slice(b"\n// unreviewed"),
            "prepared" => {
                let text = String::from_utf8(options)?;
                let original = "pub(crate) fn build_prepared(";
                assert_eq!(text.matches(original).count(), 1);
                options = text
                    .replace(original, "pub(crate) fn changed_prepared(")
                    .into_bytes();
            }
            "launch" => launch.extend_from_slice(b"\n// unreviewed"),
            _ => unreachable!(),
        }
        wrong.write(OPTIONS, &options)?;
        wrong.write(LAUNCH, &launch)?;
        let error = ci::history_callers::additional(&wrong.0, case)
            .err()
            .ok_or("Unreviewed options caller was accepted")?;
        assert_eq!(
            error.to_string(),
            if damage == "launch" {
                "Current caller changed; review historical ABI bridge"
            } else {
                "Current prepared options changed"
            }
        );
    }
    let mut overlap = case.clone();
    overlap.files.insert(LAUNCH.into(), ci::sha(&launch_before));
    assert!(ci::history_callers::additional(&root, &overlap).is_err());
    Ok(())
}
