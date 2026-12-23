use super::*;

pub fn report_directory(root: &Path, directory: &Path, modules: &[String]) -> Result<usize> {
    report_directory_with(root, directory, modules, verify_report)
}
pub fn report_directory_with(
    root: &Path,
    directory: &Path,
    modules: &[String],
    mut verify: impl FnMut(&Path, &Value) -> Result<usize>,
) -> Result<usize> {
    let paths = fs::read_dir(directory)?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .collect::<Vec<_>>();
    let expected = modules
        .iter()
        .map(|module| format!("{module}.json"))
        .collect::<BTreeSet<_>>();
    let actual = paths
        .iter()
        .filter_map(|path| path.file_name().and_then(|name| name.to_str()))
        .map(str::to_owned)
        .collect::<BTreeSet<_>>();
    if actual != expected {
        return fail("Source report directory inventory differs");
    }
    let mut total = 0;
    for path in paths {
        total += verify(root, &decode(&fs::read(path)?)?)?;
    }
    Ok(total)
}

pub fn native_command(root: &Path, phase: &str, targets: &[String]) -> Result<Command> {
    if !["build", "test"].contains(&phase) {
        return fail("Native phase must be build or test");
    }
    let mut command = Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()));
    command
        .arg("test")
        .arg("--manifest-path")
        .arg(root.join("engine-rust/Cargo.toml"))
        .args([
            "--locked",
            "--features",
            "native-product,native-browser,test-support",
            "--lib",
        ]);
    for target in targets {
        if target != "browser_adapter_live" {
            command.arg("--test").arg(target);
        }
    }
    command.args([
        "--no-fail-fast",
        "--message-format=json,json-render-diagnostics",
    ]);
    if phase == "build" {
        command.arg("--no-run");
    } else {
        command.args(["--", "--test-threads=2"]);
    }
    Ok(command)
}
/// Capture the complete bounded phase transcript even when a timeout or
/// cleanup failure prevents a command verdict. Chunk callbacks retain bytes
/// only in memory; whole-message redaction precedes every diagnostic write.
pub fn capture_native_phase(
    command: &mut Command,
    report: &Path,
    wall: Duration,
    idle: Duration,
    bytes: usize,
) -> Result<numera_core::ownership::capture::Output> {
    let mut partial = [Vec::new(), Vec::new()];
    let captured = super::super::capture_streamed(command, wall, idle, bytes, |stream, bytes| {
        partial[stream].extend_from_slice(bytes);
    });
    let (stdout, stderr) =
        super::super::evidence::retain_test_diagnostics(report, &partial[0], &partial[1])?;
    let mut progress = super::super::evidence::CargoProgress::default();
    for line in stdout.lines() {
        if let Some(line) = progress.project(line) {
            println!("{line}");
        }
    }
    if let Err(error) = &captured {
        eprintln!(
            "Native phase failed before a complete command verdict: {error}\nCaptured stderr:\n{stderr}\nRetained diagnostic: {}",
            report.display()
        );
    }
    captured
}
pub fn native_phase(root: &Path, phase: &str) -> Result<()> {
    let inventory = super::super::coverage_inventory::validate(root)?;
    let registered = targets(root)?;
    target_registration(&registered)?;
    let targets = registered
        .into_iter()
        .filter_map(|target| {
            match inventory.applicable("engine-rust", &target, std::env::consts::OS) {
                Ok(true) => Some(Ok(target)),
                Ok(false) => None,
                Err(error) => Some(Err(error)),
            }
        })
        .collect::<Result<Vec<_>>>()?;
    let mut command = native_command(root, phase, &targets)?;
    let report = root.join(format!("build/native-phase-{phase}.log"));
    let output = capture_native_phase(
        &mut command,
        &report,
        Duration::from_secs(1500),
        Duration::from_secs(300),
        8 * 1024 * 1024,
    )?;
    if output.exit != 0 {
        return fail("Required native verification failed");
    }
    if phase == "test" {
        super::super::coverage_inventory::validate_native_output(
            root,
            std::str::from_utf8(&output.stdout)?,
        )?;
    }
    Ok(())
}
pub fn verify_report(root: &Path, report: &Value) -> Result<usize> {
    let inventory = super::super::coverage_inventory::validate(root)?;
    verify_report_with(root, report, |module, row| {
        let expected = inventory.expected(
            if module == "source_ci" {
                "tools/xtask"
            } else {
                "engine-rust"
            },
            module,
            std::env::consts::OS,
        )?;
        let stdout = row["stdout"]
            .as_str()
            .filter(|v| v.len() <= 8 * 1024 * 1024)
            .ok_or("Native report lacks bounded actual named execution evidence")?;
        super::super::coverage_inventory::validate_expected_output(&expected, stdout, 0)
    })
}
pub fn verify_report_with(
    root: &Path,
    report: &Value,
    mut verify: impl FnMut(&str, &Value) -> Result<usize>,
) -> Result<usize> {
    let expected = report["modules"]
        .as_array()
        .ok_or("Native report module inventory missing")?
        .iter()
        .map(|module| {
            module
                .as_str()
                .ok_or("Native report module is not text")
                .map(str::to_owned)
        })
        .collect::<std::result::Result<BTreeSet<_>, _>>()?;
    let known = targets(root)?
        .into_iter()
        .chain(["source_ci".into()])
        .collect::<BTreeSet<_>>();
    if expected.is_empty() || !expected.is_subset(&known) {
        return fail("Native report selected unknown or empty modules");
    }
    let results = report["results"]
        .as_array()
        .ok_or("Native report results missing")?;
    let mut seen = BTreeSet::new();
    let mut total = 0;
    for row in results {
        let module = row["module"]
            .as_str()
            .ok_or("Native report module missing")?;
        if !expected.contains(module)
            || !seen.insert(module.to_owned())
            || row["exit"] != 0
            || row["settled"] != true
        {
            return fail("Native report contains missing, duplicate or failed module evidence");
        }
        let count = row["passed"]
            .as_u64()
            .filter(|count| *count > 0)
            .ok_or("Native module has no passing evidence")?;
        if row["failed"] != 0 || row["ignored"] != 0 {
            return fail("Native source evidence failed or skipped cases");
        }
        if verify(module, row)? != count as usize {
            return fail("Native reported count differs from named execution evidence");
        }
        total += count as usize;
    }
    if seen != expected {
        return fail("Native report omits a maintained module");
    }
    Ok(total)
}
pub fn source_run(root: &Path, args: &[OsString]) -> Result<()> {
    if args.len() != 3 {
        return fail("source-run requires shard shards new-output-directory");
    }
    let shard = args[0].to_string_lossy().parse::<usize>()?;
    let shards = args[1].to_string_lossy().parse::<usize>()?;
    let modules = targets(root)?
        .into_iter()
        .filter(|target| target.starts_with("source_"))
        .collect::<Vec<_>>();
    let modules = partition(&modules, shard, shards)?;
    let output = PathBuf::from(&args[2]);
    fs::create_dir(&output)?;
    let started = SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs_f64();
    let mut checkpoint = Checkpoint::new(modules.clone(), 1, started)?;
    let mut results = Vec::new();
    let counts_pattern = regex::Regex::new(
        r"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;",
    )?;
    for module in &modules {
        checkpoint.begin_module(module)?;
        save(&output.join("checkpoint.json"), &checkpoint)?;
        let remaining =
            checkpoint.end - SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs_f64();
        if remaining <= 0.0 {
            return fail("Source partition exhausted its600second budget");
        }
        let mut command = Command::new("cargo");
        command
            .arg("test")
            .arg("--manifest-path")
            .arg(root.join("engine-rust/Cargo.toml"))
            .args([
                "--locked",
                "--features",
                "native-product,native-browser,test-support",
                "--test",
                module,
                "--",
                "--test-threads=2",
                "--color=never",
            ]);
        let result = capture(
            &mut command,
            Duration::from_secs_f64(remaining),
            Duration::from_secs_f64(remaining.min(120.0)),
            8 * 1024 * 1024,
        )?;
        fs::write(output.join(format!("{module}.stdout")), &result.stdout)?;
        let text = std::str::from_utf8(&result.stdout)?;
        if result.exit == 0 {
            super::super::coverage_inventory::validate_target_output(
                root,
                "engine-rust",
                module,
                std::env::consts::OS,
                text,
                0,
            )?;
        }
        let counts = counts_pattern
            .captures(text)
            .ok_or("Native module has no complete test verdict")?;
        let number = |index| -> Result<u64> {
            Ok(counts
                .get(index)
                .ok_or("Verdict field missing")?
                .as_str()
                .parse()?)
        };
        let exit = if result.exit == 0 {
            0
        } else if result.exit == 101 {
            1
        } else {
            return fail("Native module exit does not prove settled test completion");
        };
        checkpoint.finish_module(module, exit)?;
        save(&output.join("checkpoint.json"), &checkpoint)?;
        results.push(json!({"module":module,"exit":exit,"settled":true,"passed":number(1)?,"failed":number(2)?,"ignored":number(3)?,"stdout":text}));
    }
    let report = json!({"schema":1,"modules":modules,"results":results});
    save(&output.join("report.json"), &report)?;
    verify_report(root, &report)?;
    Ok(())
}

/// Maintenance selectors use the same native Cargo registration as full CI.
pub fn seam(root: &Path, scope: &str, phase: &str) -> Result<()> {
    if scope == "profiles" {
        return native_phase(root, phase);
    }
    let target = match scope {
        "identity-script" | "init-script" => "init_script_parity",
        "browser-options" => "browser_options_parity",
        "browser-admission" => "browser_launch_admission",
        "browser-resources" => "browser_resources_parity",
        "browser-ip" => "browser_ip_parity",
        "browser-hints" => "browser_hints_parity",
        "browser-cookies" => "browser_cookies_parity",
        "browser-extensions" => "browser_extensions_parity",
        "browser-startup" => "browser_startup_parity",
        "cookie-export" => "cookie_export_parity",
        "http-fields" => "http_fields_parity",
        "profile-write" => "profile_write_parity",
        "profile-overview" => "profile_overview_parity",
        "profile-batch" => "profile_batch_parity",
        "profile-http-import" => "profile_http_import_parity",
        "profile-http-delete" => "profile_http_delete_parity",
        "ready" => "ready_parity",
        _ => return fail("Unknown native maintenance seam"),
    };
    let registered = targets(root)?;
    target_registration(&registered)?;
    if !registered.iter().any(|name| name == target) {
        return fail("Native maintenance target is missing");
    }
    let output = super::super::owned::run(
        root,
        &mut native_command(root, phase, &[target.into()])?,
        super::super::owned::limits(
            Duration::from_secs(900),
            Duration::from_secs(300),
            8 * 1024 * 1024,
        ),
    )?;
    let mut projection = super::super::evidence::CargoProgress::default();
    for line in std::str::from_utf8(&output.command.stdout)?.lines() {
        if let Some(line) = projection.project(line) {
            println!("{line}");
        }
    }
    if output.command.exit != 0 {
        return fail("Required native maintenance seam failed");
    }
    Ok(())
}
