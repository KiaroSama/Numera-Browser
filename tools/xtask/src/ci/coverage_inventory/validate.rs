use super::*;
use scanner::Scanner;

pub fn validate(root: &Path) -> Result<Inventory> {
    let baseline = decode(&fs::read(root.join("docs/rust-test-baseline.json"))?)?;
    let maps = MAPS
        .iter()
        .map(|name| decode(&fs::read(root.join("docs").join(name))?))
        .collect::<Result<Vec<_>>>()?;
    validate_documents(root, &baseline, &maps)
}
/// Public pure-document input allows the existing gate cases to mutate the real
/// inventory without changing files or adding a parallel count-only test suite.
pub fn validate_documents(root: &Path, baseline: &Value, maps: &[Value]) -> Result<Inventory> {
    let (source_ids, native_names) = frozen(baseline)?;
    if maps.len() != MAPS.len() {
        return fail("Exactly12 maintained source maps are required");
    }
    let mut scanner = Scanner {
        root,
        files: BTreeMap::new(),
        declarations: BTreeMap::new(),
    };
    scanner.target("engine-rust", "lib", &root.join("engine-rust/src/lib.rs"))?;
    for entry in fs::read_dir(root.join("engine-rust/tests"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|s| s == "rs") {
            scanner.target(
                "engine-rust",
                path.file_stem()
                    .and_then(|s| s.to_str())
                    .ok_or("Test target is not text")?,
                &path,
            )?;
        }
    }
    for target in ["source_ci", "source_acceptance"] {
        scanner.target(
            "tools/xtask",
            target,
            &root.join(format!("tools/xtask/tests/{target}.rs")),
        )?;
    }
    let mut inventory = Inventory {
        targets: BTreeMap::new(),
    };
    let mut seen = BTreeSet::new();
    let mut global_names = BTreeSet::new();
    for map in maps {
        if map["native_only"] != true || map["baseline_source_commit"] != SOURCE_COMMIT {
            return fail("Source map is not native or uses a different baseline");
        }
        let rows = map["cases"].as_array().ok_or("Source map cases missing")?;
        let count = map
            .get("count")
            .or_else(|| map.get("source_count"))
            .and_then(Value::as_u64)
            .ok_or("Source map count missing")?;
        if count as usize != rows.len() || rows.is_empty() {
            return fail("Source map declared count differs");
        }
        if map
            .get("implemented_count")
            .is_some_and(|n| n.as_u64() != Some(count))
        {
            return fail("Source map has pending native case declarations");
        }
        let mut kinds = BTreeMap::<&str, usize>::new();
        for row in rows {
            let id = row
                .get("python_id")
                .or_else(|| row.get("source_id"))
                .and_then(Value::as_str)
                .ok_or("Source case identity missing")?;
            if !source_ids.contains(id) || !seen.insert(id.to_owned()) {
                return fail(format!(
                    "Missing, duplicate or unknown source identity: {id}"
                ));
            }
            let kind = if id
                .split_once("::")
                .ok_or("Source identity is unqualified")?
                .1
                .contains('[')
            {
                "parameterized"
            } else {
                "standard"
            };
            if row
                .get("original_type")
                .or_else(|| row.get("case_type"))
                .and_then(Value::as_str)
                != Some(kind)
            {
                return fail(format!("Original test kind differs: {id}"));
            }
            *kinds.entry(kind).or_default() += 1;
            let name = row["rust_test"]
                .as_str()
                .filter(|s| !s.is_empty())
                .ok_or("Source ID has no actual Rust test name")?;
            let file = row["rust_file"]
                .as_str()
                .ok_or("Source ID has no Rust test declaration")?;
            safe_file(root, file)?;
            let (crate_name, target) = source_target(file)?;
            if let Some(mapped) = row.get("crate").and_then(Value::as_str)
                && crate_key(mapped)? != crate_name
            {
                return fail("Mapped crate differs from actual test file");
            }
            if row
                .get("target")
                .and_then(Value::as_str)
                .is_some_and(|s| s != target)
            {
                return fail("Mapped target differs from actual test file");
            }
            let declaration = scanner
                .declarations
                .get(&(crate_name.clone(), target.clone(), name.into()))
                .ok_or_else(|| {
                    std::io::Error::other(format!(
                        "Mapped test is not declared: {crate_name}/{target}/{name}"
                    ))
                })?;
            let mask = source_mask(id);
            if declaration.file != file
                || declaration.mask != mask
                || declaration.ignored != 0
                || declaration
                    .source
                    .as_deref()
                    .is_some_and(|source| source != id)
            {
                return fail(format!(
                    "Source declaration identity, kind or platform differs: {id}"
                ));
            }
            if let Some(platforms) = row.get("native_platforms") {
                let platforms = strings(platforms)?;
                let mut declared = 0;
                for platform in platforms {
                    let bit = platform_bit(&platform)?;
                    if declared & bit != 0 {
                        return fail("Duplicate mapped platform");
                    }
                    declared |= bit;
                }
                if declared != mask {
                    return fail(format!(
                        "Mapped platform differs from original applicability: {id}"
                    ));
                }
            }
            if !global_names.insert(name.to_owned()) {
                return fail("Ambiguous source name across crates/targets");
            }
            if inventory
                .targets
                .entry((crate_name, target))
                .or_default()
                .insert(name.into(), Case { mask })
                .is_some()
            {
                return fail("Duplicate Rust test name within crate/target");
            }
        }
        if let Some(header) = map.get("case_types") {
            for (kind, count) in kinds {
                if header[kind].as_u64() != Some(count as u64) {
                    return fail("Source map test-kind summary differs");
                }
            }
        }
    }
    if seen != source_ids {
        return fail("Source maps do not contain the exact frozen3418 identities");
    }
    let mut native_seen = BTreeSet::new();
    for ((crate_name, target, name), declaration) in &scanner.declarations {
        if crate_name == "engine-rust" && !target.starts_with("source_") {
            if !native_seen.insert(name.clone()) {
                return fail(format!(
                    "Native294 test name is missing, extra or duplicated: {name}"
                ));
            }
            if native_names.contains(name)
                && (declaration.mask != native_mask(name)
                    || declaration.ignored != if name == LIVE { ALL } else { 0 })
            {
                return fail(format!(
                    "Native294 platform/ignore applicability differs: {name}"
                ));
            }
            if !native_names.contains(name) && declaration.ignored != 0 {
                return fail(format!("New native test must not be ignored: {name}"));
            }
            if !global_names.insert(name.clone()) {
                return fail("Native/source report names overlap");
            }
            inventory
                .targets
                .entry((crate_name.clone(), target.clone()))
                .or_default()
                .insert(
                    name.clone(),
                    Case {
                        mask: declaration.mask,
                    },
                );
        }
    }
    if !native_names.is_subset(&native_seen) {
        return fail("An original native294 test declaration was removed");
    }
    // An unmapped source declaration is as serious as a missing mapped one.
    for (crate_name, target, name) in scanner.declarations.keys() {
        if target.starts_with("source_")
            && !inventory
                .targets
                .get(&(crate_name.clone(), target.clone()))
                .is_some_and(|rows| rows.contains_key(name))
        {
            return fail(format!(
                "Unmapped extra source test declaration: {crate_name}/{target}/{name}"
            ));
        }
    }
    Ok(inventory)
}

/// Every nonempty sequential harness block must finish; every expected name
/// must appear once with outcome ok. Ignored, filtered, duplicate and extra
/// names fail even when Cargo itself exited successfully.
fn checked_output(
    expected: &BTreeSet<String>,
    text: &str,
    exit: i32,
    filtered: usize,
    single: bool,
) -> Result<usize> {
    if exit != 0 || expected.is_empty() {
        return fail("Test execution failed or expected inventory is empty");
    }
    let summary = regex::Regex::new(&format!(
        r"^test result: ok\. (\d+) passed; 0 failed; 0 ignored; 0 measured; {filtered} filtered out; finished in [0-9.]+s$",
    ))?;
    let mut active: Option<(usize, usize)> = None;
    let mut passed = BTreeSet::new();
    let mut complete = 0;
    for line in text.lines() {
        if let Some(count) = line
            .strip_prefix("running ")
            .and_then(|s| s.strip_suffix(" tests"))
            .or_else(|| {
                line.strip_prefix("running ")
                    .and_then(|s| s.strip_suffix(" test"))
            })
        {
            let count = count.parse::<usize>()?;
            if count == 0 || active.replace((count, 0)).is_some() {
                return fail("Empty, nested or incomplete test execution block");
            }
        } else if let Some((name, outcome)) = line
            .strip_prefix("test ")
            .and_then(|s| s.rsplit_once(" ... "))
        {
            let Some((_, count)) = active.as_mut() else {
                return fail("Named outcome is outside a test execution block");
            };
            if outcome != "ok" || !expected.contains(name) || !passed.insert(name.to_owned()) {
                return fail(format!(
                    "Missing, duplicate, ignored, failed or extra test outcome: {name}"
                ));
            }
            *count += 1;
        } else if line.starts_with("test result:") {
            let (announced, observed) = active
                .take()
                .ok_or("Test verdict has no started execution")?;
            let reported = summary
                .captures(line)
                .and_then(|c| c.get(1))
                .map(|n| n.as_str().parse::<usize>())
                .transpose()?
                .ok_or("Test summary is failed, skipped, filtered or malformed")?;
            if announced != observed || observed != reported {
                return fail("Test summary/count differs from actual named outcomes");
            }
            complete += 1;
        }
    }
    if active.is_some() || complete == 0 || (single && complete != 1) || &passed != expected {
        return fail("Executed test IDs do not equal the maintained applicable inventory");
    }
    Ok(passed.len())
}
pub fn validate_expected_output(
    expected: &BTreeSet<String>,
    text: &str,
    exit: i32,
) -> Result<usize> {
    checked_output(expected, text, exit, 0, false)
}
/// Only an explicit canonical selection may report filtered tests. The skipped
/// count must equal the remaining applicable names in that same target.
pub fn validate_selected_output(
    available: &BTreeSet<String>,
    selected: &BTreeSet<String>,
    text: &str,
    exit: i32,
) -> Result<usize> {
    if selected.is_empty() || !selected.is_subset(available) {
        return fail("Explicit selection is empty or contains an unknown test identity");
    }
    checked_output(selected, text, exit, available.len() - selected.len(), true)
}
pub fn validate_target_output(
    root: &Path,
    crate_name: &str,
    target: &str,
    platform: &str,
    text: &str,
    exit: i32,
) -> Result<usize> {
    validate_expected_output(
        &validate(root)?.expected(crate_name, target, platform)?,
        text,
        exit,
    )
}
pub fn validate_native_output(root: &Path, text: &str) -> Result<usize> {
    validate_expected_output(
        &validate(root)?.native_expected(std::env::consts::OS)?,
        text,
        0,
    )
}
