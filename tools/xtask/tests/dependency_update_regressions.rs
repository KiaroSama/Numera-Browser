use numera_xtask::ci::{self, workflow};
use serde_json::{Value, json};
use std::{collections::BTreeSet, fs, path::Path};

#[allow(dead_code)]
#[path = "../../test-support/cargo_artifacts.rs"]
mod cargo_artifacts;

#[test]
fn cargo_artifacts_collects_build_script_link_search_paths_for_flat_and_split_layouts()
-> ci::Result<()> {
    use cargo_artifacts::{collect_build_script_link_search_paths, parse_link_search_directive};

    for (line, expected) in [
        (
            "cargo:rustc-link-search=native=C:/a b/lib",
            Some((Some("native"), "C:/a b/lib")),
        ),
        (
            "cargo::rustc-link-search=all=/a/lib",
            Some((Some("all"), "/a/lib")),
        ),
        ("cargo:rustc-link-search=/a/lib", Some((None, "/a/lib"))),
        ("cargo:rustc-link-search=/a=b/lib", Some((None, "/a=b/lib"))),
        ("cargo:rustc-link-search=", None),
        ("cargo::rustc-link-search=native=", None),
        ("cargo::rustc-link-lib=example", None),
        ("prefix cargo:rustc-link-search=/a/lib", None),
    ] {
        assert_eq!(parse_link_search_directive(line), expected, "{line}");
    }

    let temp = ci::migration::Temporary::new(&std::env::temp_dir(), &Default::default(), "win32")?;
    let root = temp.path();
    let native = root.join("native libs");
    let fallback = root.join("fallback");
    fs::create_dir(&native)?;
    fs::create_dir(&fallback)?;
    let native = native.to_str().ok_or("Non-UTF-8 fixture path")?;
    let fallback = fallback.to_str().ok_or("Non-UTF-8 fixture path")?;
    let split = root.join("split");
    let run = split.join("example/hash/run");
    let legacy = split.join("example/hash/build-script-execution");
    fs::create_dir_all(&run)?;
    fs::create_dir_all(&legacy)?;
    let mut output = format!(
        "cargo::rustc-link-search=native={native}\r\ncargo:rustc-link-search=native={native}\r\ncargo:rustc-link-search=native={native}/missing\r\n"
    )
    .into_bytes();
    output.extend_from_slice(b"cargo:rustc-link-search=native=\xff\n");
    fs::write(run.join("stdout"), output)?;
    fs::write(
        legacy.join("output"),
        format!("cargo:rustc-link-search=all={fallback}\n"),
    )?;
    assert_eq!(
        collect_build_script_link_search_paths(&split, true)?,
        [format!("all={fallback}"), format!("native={native}")]
    );
    let flat = root.join("flat");
    let package = flat.join("example-hash");
    fs::create_dir_all(&package)?;
    fs::write(
        package.join("output"),
        format!("cargo:rustc-link-search={native}\n"),
    )?;
    assert_eq!(
        collect_build_script_link_search_paths(&flat, false)?,
        [native]
    );
    assert!(collect_build_script_link_search_paths(&root.join("missing"), false)?.is_empty());
    temp.finish()
}

#[test]
fn owned_windows_teardown_settle_allows_only_complete_verified_conhost_or_accounting_cap() {
    use ci::owned::transient_windows_teardown_only as allows;

    let conhost = json!({
        "wait": "live", "leader": false, "membership": "verified", "image_class": "conhost"
    });
    let report = json!({"complete": true, "members": [conhost.clone()]});
    assert!(allows("accounting-cap", &Value::Null));
    assert!(allows("live-member", &report));
    assert!(!allows("original-deadline", &report));

    let mut with_exited = report.clone();
    with_exited["omitted_members"] = json!(0);
    assert!(allows("live-member", &with_exited));
    with_exited["members"] = json!([conhost.clone(), {"wait": "exited"}]);
    assert!(allows("live-member", &with_exited));

    for (key, value) in [
        ("complete", json!(false)),
        ("omitted_members", json!(1)),
        ("omitted_members", json!("0")),
        ("members", json!([])),
        ("members", json!([{ "wait": "exited" }])),
    ] {
        let mut changed = report.clone();
        changed[key] = value;
        assert!(!allows("live-member", &changed), "{changed}");
    }
    for (key, value) in [
        ("leader", json!(true)),
        ("membership", json!("unverified")),
        ("image_class", json!("rustc")),
        ("image_class", json!("unclassified")),
        ("wait", json!("unknown")),
    ] {
        let mut changed = conhost.clone();
        changed[key] = value;
        let single = json!({"complete": true, "members": [changed.clone()]});
        let mixed = json!({"complete": true, "members": [conhost.clone(), changed]});
        assert!(!allows("live-member", &single), "{single}");
        assert!(!allows("live-member", &mixed), "{mixed}");
    }
}

const COMPOSITES: &[&str] = &[
    "/.github/actions/native-candidate-acceptance",
    "/.github/actions/source-module-checkpoints",
];

fn configuration() -> ci::Result<Value> {
    workflow::parse(&fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.github/dependabot.yml"),
    )?)
}

fn external_action(value: &Value) -> bool {
    match value {
        Value::Object(fields) => {
            fields
                .get("uses")
                .and_then(Value::as_str)
                .is_some_and(|value| {
                    value.contains('@') && !value.starts_with("./") && !value.starts_with("$/")
                })
                || fields.values().any(external_action)
        }
        Value::Array(values) => values.iter().any(external_action),
        _ => false,
    }
}

#[test]
fn every_nested_external_action_manifest_has_a_dependabot_update_entry() -> ci::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let configuration = configuration()?;
    workflow::dependency_updates(&configuration)?;
    let updates = configuration["updates"]
        .as_array()
        .ok_or("Update list missing")?;
    let mut found = BTreeSet::new();
    for entry in fs::read_dir(root.join(".github/actions"))? {
        let directory = entry?.path();
        if !directory.is_dir() {
            continue;
        }
        for filename in ["action.yml", "action.yaml"] {
            let path = directory.join(filename);
            if !path.is_file() || !external_action(&workflow::parse(&fs::read_to_string(path)?)?) {
                continue;
            }
            let name = directory
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or("Action name invalid")?;
            let expected = format!("/.github/actions/{name}");
            assert_eq!(
                updates
                    .iter()
                    .filter(|row| row["package-ecosystem"] == "github-actions"
                        && row["directory"] == expected)
                    .count(),
                1,
                "The root workflow scan does not cover {expected}"
            );
            found.insert(expected);
        }
    }
    assert_eq!(
        found,
        COMPOSITES.iter().map(|name| (*name).to_owned()).collect()
    );
    Ok(())
}

#[test]
fn dependency_contract_refuses_missing_disabled_or_ambiguous_composite_entries() -> ci::Result<()> {
    let configuration = configuration()?;
    for directory in COMPOSITES {
        for damage in ["missing", "duplicate", "unknown", "unscheduled", "disabled"] {
            let mut changed = configuration.clone();
            let updates = changed["updates"]
                .as_array_mut()
                .ok_or("Update list missing")?;
            let index = updates
                .iter()
                .position(|row| {
                    row["package-ecosystem"] == "github-actions" && row["directory"] == *directory
                })
                .ok_or("Composite update entry missing")?;
            match damage {
                "missing" => {
                    updates.remove(index);
                }
                "duplicate" => updates.push(updates[index].clone()),
                "unknown" => updates[index]["directory"] = json!("/.github/actions/unreviewed"),
                "unscheduled" => updates[index]["schedule"] = json!({}),
                "disabled" => updates[index]["open-pull-requests-limit"] = json!(0),
                _ => unreachable!(),
            }
            assert!(
                workflow::dependency_updates(&changed).is_err(),
                "Accepted {damage}: {directory}"
            );
        }
    }
    Ok(())
}

#[test]
fn parser_lock_updates_remain_unique_enabled_and_scheduled() -> ci::Result<()> {
    let configuration = configuration()?;
    workflow::dependency_updates(&configuration)?;
    let directory = "/engine-rust/requirements/scrapling-parser";
    for damage in ["missing", "duplicate", "unknown", "unscheduled", "disabled"] {
        let mut changed = configuration.clone();
        let updates = changed["updates"]
            .as_array_mut()
            .ok_or("Update list missing")?;
        let index = updates
            .iter()
            .position(|row| row["package-ecosystem"] == "pip" && row["directory"] == directory)
            .ok_or("The optional parser dependency lock lacks update coverage")?;
        match damage {
            "missing" => {
                updates.remove(index);
            }
            "duplicate" => updates.push(updates[index].clone()),
            "unknown" => updates[index]["directory"] = json!("/unreviewed-python"),
            "unscheduled" => updates[index]["schedule"] = json!({}),
            "disabled" => updates[index]["open-pull-requests-limit"] = json!(0),
            _ => unreachable!(),
        }
        assert!(
            workflow::dependency_updates(&changed).is_err(),
            "Accepted {damage} parser lock update coverage"
        );
    }
    for interval in ["daily", "weekly"] {
        let mut changed = configuration.clone();
        let row = changed["updates"]
            .as_array_mut()
            .ok_or("Update list missing")?
            .iter_mut()
            .find(|row| row["package-ecosystem"] == "pip")
            .ok_or("Parser update row missing")?;
        row["schedule"]["interval"] = json!(interval);
        workflow::dependency_updates(&changed)?;
    }
    Ok(())
}
