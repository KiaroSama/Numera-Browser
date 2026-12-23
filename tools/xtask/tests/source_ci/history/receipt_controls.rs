use super::*;

pub(super) fn capture_caller_controls() -> TestResult {
    const PRIMARY: &str = "engine-rust/src/ownership/capture.rs";
    const UNITS: &str = "engine-rust/src/ownership/capture_units.rs";
    const ADAPTER: &str = "engine-rust/src/browser/adapter.rs";
    let root = root();
    let cases = history::Registry::read()?.cases()?;
    assert_eq!(cases.len(), 99);
    let case = cases.get(40).ok_or("Reviewed capture case missing")?;
    let selected = ci::git(&root, &["show", &format!("{}:{PRIMARY}", case.commit)])?;
    assert_eq!(
        ci::sha(&selected),
        "aa93ca78468acf0874bf58cf6e1fbd3ca70c7990146ce36e92ff4c3285c51e54"
    );
    let primary_before = fs::read(root.join(PRIMARY))?;
    let before = [
        (UNITS, fs::read(root.join(UNITS))?),
        (ADAPTER, fs::read(root.join(ADAPTER))?),
    ];
    let bridges = ci::history_compat::additional_callers(&root, case)?;
    assert_eq!(bridges.len(), 2);
    for ((name, bridge), (path, original)) in bridges.iter().zip(&before) {
        assert_eq!(name.as_str(), *path);
        assert!(!case.files.contains_key(*path) && !case.companions.contains_key(*path));
        assert_eq!(bridge.receipt["before_sha256"], ci::sha(original));
        assert_eq!(bridge.receipt["after_sha256"], ci::sha(&bridge.bytes));
        assert_eq!(bridge.receipt["historical_source_path"], PRIMARY);
        assert_eq!(
            bridge.receipt["historical_source_sha256"],
            ci::sha(&selected)
        );
        assert_eq!(bridge.receipt["selected_primary_bytes_unchanged"], true);
        assert_eq!(
            bridge.receipt["caller_only_current_green_probe_sha256"],
            "a7b104c8ab212a471a8fe64be3712e3f4507e724f97d458ecf64d97fc59b1924"
        );
        assert!(
            bridge.receipt["secondary_diagnostic_limitation"]
                .as_str()
                .ok_or("Missing historical limitation")?
                .contains("original capture error remains fatal")
        );
        assert_eq!(fs::read(root.join(path))?, *original);
    }
    assert_eq!(
        ci::sha(&bridges[0].1.bytes),
        "c0ce84fc39ef1af75e56033fe485b233743a5b29d07a5a2c88d2b7289189808f"
    );
    assert_eq!(
        ci::sha(&bridges[1].1.bytes),
        "61ad4f2c8c23f4f4fa39e91027b798a560e50517fc51c4c7d67c7fb2d89b2553"
    );
    assert_eq!(fs::read(root.join(PRIMARY))?, primary_before);
    assert_eq!(ci::sha(&selected), case.files[PRIMARY]);
    // Every selector is independent; none may broaden the reviewed graph.
    for damage in [
        "commit",
        "primary",
        "extra-selected",
        "companion",
        "platform",
        "symptom",
    ] {
        let mut changed = case.clone();
        match damage {
            "commit" => changed.commit = "0".repeat(40),
            "primary" => {
                changed.files.insert(PRIMARY.into(), "0".repeat(64));
            }
            "extra-selected" => {
                changed.files.insert(UNITS.into(), ci::sha(&before[0].1));
            }
            "companion" => {
                changed.companions.insert(
                    ADAPTER.into(),
                    history::Source {
                        commit: case.commit.clone(),
                        sha256: ci::sha(&before[1].1),
                    },
                );
            }
            "platform" => changed.platform = Some("linux".into()),
            "symptom" => changed.symptom.push_str(" changed"),
            _ => unreachable!(),
        }
        assert!(
            ci::history_compat::additional_callers(&root, &changed).is_err(),
            "capture caller guard accepted {damage}"
        );
    }
    for damage in ["target", "test"] {
        let mut changed = case.clone();
        if damage == "target" {
            changed.target.push_str("_other");
        } else {
            changed.test.push_str("_other");
        }
        assert!(ci::history_compat::additional_callers(&root, &changed)?.is_empty());
    }
    for damaged_path in [UNITS, ADAPTER] {
        let wrong = Temp::new("unreviewed capture caller")?;
        for (path, original) in &before {
            let mut bytes = original.clone();
            if *path == damaged_path {
                bytes.extend_from_slice(b"\n// unreviewed");
            }
            wrong.write(path, &bytes)?;
        }
        assert!(ci::history_compat::additional_callers(&wrong.0, case).is_err());
    }
    Ok(())
}
pub(super) fn browser_receipt_caller_controls() -> TestResult {
    const CLAIMS: &str = "engine-rust/src/ownership/claims.rs";
    const SESSION: &str = "engine-rust/src/ownership/session.rs";
    const REPORT: &str = "engine-rust/src/ownership/unit_report.rs";
    const MODULE: &str = "engine-rust/src/ownership/mod.rs";
    let root = root();
    let cases = history::Registry::read()?.cases()?;
    for (test, primary, caller) in [
        (
            "diagnostics::claim_diagnostics_match_original_truth_and_display_without_changing_records",
            CLAIMS,
            SESSION,
        ),
        (
            "receipt_tokens_match_original_without_resolving_invalid_transfers",
            REPORT,
            MODULE,
        ),
    ] {
        let case = cases
            .iter()
            .find(|case| case.test == test)
            .ok_or("Ownership history case absent")?;
        let selected = ci::git(&root, &["show", &format!("{}:{primary}", case.commit)])?;
        assert_eq!(ci::sha(&selected), case.files[primary]);
        let primary_before = fs::read(root.join(primary))?;
        let caller_before = fs::read(root.join(caller))?;
        let bridges = ci::history_callers::additional(&root, case)?;
        assert_eq!(bridges.len(), 1);
        let (path, bridge) = &bridges[0];
        assert_eq!(path, caller);
        assert!(!case.files.contains_key(caller) && !case.companions.contains_key(caller));
        assert_eq!(bridge.receipt["before_sha256"], ci::sha(&caller_before));
        assert_eq!(bridge.receipt["after_sha256"], ci::sha(&bridge.bytes));
        assert_eq!(bridge.receipt["selected_primary_bytes_unchanged"], true);
        let changed = std::str::from_utf8(&bridge.bytes)?;
        if primary == CLAIMS {
            assert_eq!(bridge.receipt["session_spawn_executed"], false);
            assert_eq!(bridge.receipt["session_cleanup_executed"], false);
            assert!(!changed.contains("claims::take_with_browser_units("));
            assert!(!changed.contains("claims::release_before("));
            assert!(changed.contains("claims::take(&self.root, &self.id, tree, &self.host, what)"));
            assert!(changed.contains("claims::release(&self.root, &self.id, claim, tree)?"));
        } else {
            assert_eq!(
                bridge.receipt["included_source_sha256"],
                ci::sha(&primary_before)
            );
            let parsed = syn::parse_file(changed)?;
            let module = parsed
                .items
                .iter()
                .find_map(|item| match item {
                    syn::Item::Mod(module) if module.ident == "unit_report" => Some(module),
                    _ => None,
                })
                .ok_or("Historical receipt public wrapper absent")?;
            let (_, exports) = module
                .content
                .as_ref()
                .ok_or("Historical receipt wrapper is not inline")?;
            fn names(tree: &syn::UseTree, result: &mut Vec<String>) {
                match tree {
                    syn::UseTree::Path(path) => names(&path.tree, result),
                    syn::UseTree::Name(name) => result.push(name.ident.to_string()),
                    syn::UseTree::Group(group) => {
                        for item in &group.items {
                            names(item, result);
                        }
                    }
                    syn::UseTree::Glob(_) => result.push("*".into()),
                    syn::UseTree::Rename(_) => panic!("Unreviewed historical receipt alias"),
                }
            }
            let mut actual = Vec::new();
            for item in exports {
                let syn::Item::Use(item) = item else {
                    panic!("Historical receipt wrapper adds a replacement implementation")
                };
                names(&item.tree, &mut actual);
            }
            actual.sort();
            let mut expected = [
                "*",
                "diagnostic",
                "read_before",
                "record_browser_for_owner",
                "record_browser_scoped_for_owner",
                "SpawnIntent",
                "begin_transfer",
                "empty_before",
            ];
            expected.sort();
            assert_eq!(actual.as_slice(), expected.as_slice());
            assert!(changed.contains("pub use super::frozen_unit_report::*;"));
            assert!(!changed.contains("pub use super::later_receipt_support::*;"));
        }
        assert_eq!(fs::read(root.join(primary))?, primary_before);
        assert_eq!(fs::read(root.join(caller))?, caller_before);
        let wrong = Temp::new("unknown-browser-receipt-history-caller")?;
        wrong.write(
            caller,
            &[caller_before.as_slice(), b"\n// unreviewed"].concat(),
        )?;
        if primary == REPORT {
            wrong.write(REPORT, &primary_before)?;
        }
        assert!(ci::history_callers::additional(&wrong.0, case).is_err());
    }
    Ok(())
}
pub(super) fn clock_and_pool_caller_controls() -> TestResult {
    let root = root();
    let cases = history::Registry::read()?.cases()?;
    let clock = cases
        .iter()
        .find(|case| {
            case.test == "relative_activity_http_matches_original_without_rewriting_storage"
        })
        .ok_or("Clock historical case missing")?;
    let fixture = "engine-rust/tests/profile_read_parity.rs";
    let before = fs::read(root.join(fixture))?;
    let replacement =
        ci::history_callers::clock_caller(clock, &before)?.ok_or("Clock caller bridge absent")?;
    assert_eq!(replacement.receipt["before_sha256"], ci::sha(&before));
    assert_eq!(
        replacement.receipt["after_sha256"],
        ci::sha(&replacement.bytes)
    );
    assert!(String::from_utf8_lossy(&replacement.bytes).contains("original_inputs"));
    assert!(String::from_utf8_lossy(&replacement.bytes).contains("expected.len(), 24"));
    assert!(
        ci::history_callers::clock_caller(
            clock,
            &[before.as_slice(), b"\n// unknown fixture"].concat()
        )
        .is_err()
    );
    let symptom = "Relative activity HTTP status differs: \"true\"";
    let valid = failed_transcript(&clock.test, symptom).replace(
        "\n\nfailures:\n    ",
        "\n  left: Number(500)\n right: Number(200)\n\nfailures:\n    ",
    );
    for (text, accepted) in [
        (valid.clone(), true),
        (valid.replace("Number(500)", "Number(401)"), false),
        (valid.replace("Number(200)", "Number(201)"), false),
        (valid.replace("  left: Number(500)\n", ""), false),
        (
            format!(
                "  left: Number(500)\n right: Number(200)\n{}",
                valid.replace("Number(500)", "Number(401)")
            ),
            false,
        ),
        (
            valid.replace("differs: \"true\"", "differs: \"future\""),
            false,
        ),
    ] {
        let mut evidence = ci::history_callers::negative_evidence(clock);
        for line in text.lines() {
            evidence.accept(line);
        }
        assert_eq!(evidence.verify(101).is_ok(), accepted);
    }
    assert_eq!(fs::read(root.join(fixture))?, before);
    let pool = cases
        .iter()
        .find(|case| case.target == "pool_parse_parity")
        .ok_or("Pool historical case missing")?;
    let before_pool = fs::read(root.join("engine-rust/src/pool.rs"))?;
    let bridges = ci::history_callers::additional(&root, pool)?;
    assert_eq!(bridges.len(), 2);
    for (path, bridge) in bridges {
        assert!(!pool.files.contains_key(&path) && !pool.companions.contains_key(&path));
        assert_eq!(
            bridge.receipt["before_sha256"],
            ci::digest(&root.join(&path))?
        );
        assert_eq!(bridge.receipt["after_sha256"], ci::sha(&bridge.bytes));
        if path.ends_with("acquisition_routes.rs") {
            for field in [
                "NUMERA_UPDATE_TOKEN",
                "NUMERA_UPDATE_TICKET",
                "NUMERA_UPDATE_ACTIVATION",
                "NUMERA_NATIVE_JOB_GATE",
            ] {
                assert!(String::from_utf8_lossy(&bridge.bytes).contains(field));
            }
        } else {
            let launch = std::str::from_utf8(&bridge.bytes)?;
            assert!(
                launch.contains("family.options_backend()") && launch.contains("options::build(")
            );
        }
    }
    assert_eq!(fs::read(root.join("engine-rust/src/pool.rs"))?, before_pool);
    let path = "engine-rust/src/network/proxy_check.rs";
    let source = pool.companions.get(path).ok_or("Relay companion absent")?;
    let old = ci::git(&root, &["show", &format!("{}:{path}", source.commit)])?;
    assert_eq!(ci::sha(&old), source.sha256);
    let replacement = ci::history_callers::companion(pool, path, source, &old)?
        .ok_or("Relay caller bridge absent")?;
    assert!(String::from_utf8_lossy(&replacement.bytes).contains("Url::parse(&relay_url)"));
    let mut primary = pool.clone();
    primary.companions.remove(path);
    primary.files.insert(path.into(), source.sha256.clone());
    assert!(ci::history_callers::companion(&primary, path, source, &old)?.is_none());
    Ok(())
}
