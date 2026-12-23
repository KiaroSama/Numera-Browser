use super::*;

pub fn run(candidate: &Path, path: &Path) -> Result<Value> {
    use numera_core::ownership::resources::{ResourceFailure, ResourceGuard};

    ci::regular(candidate, false)?;
    let fixture = Fixture::create(path)?;
    let result = (|| {
        // Windows initializes its process-wide WinSock provider on first
        // socket use. Exercise the loopback provider and close the probe
        // sockets before measuring resources owned by the actual workload.
        #[cfg(windows)]
        {
            let listener = TcpListener::bind(SocketAddr::from(([127, 0, 0, 1], 0)))?;
            listener.set_nonblocking(true)?;
            let client =
                TcpStream::connect_timeout(&listener.local_addr()?, Duration::from_secs(2))?;
            let (accepted, _) = listener.accept()?;
            drop((client, accepted, listener));
            initialize_windows_stdio()?;
        }
        let guard = ResourceGuard::new()?;
        let root = fixture.path().join("data");
        fs::create_dir(&root)?;
        let created = execute(
            candidate_command(candidate, &root).args(["create", "Acceptance α 日本語", "--json"]),
            None,
        )?;
        if created.exit != 0 || !created.stderr.is_empty() {
            return fail("Native acceptance create command failed");
        }
        let created = ci::decode(created.stdout.as_bytes())?;
        let created = created
            .get("profile")
            .ok_or("Native acceptance create profile missing")?;
        let id = created["id"]
            .as_str()
            .ok_or("Native acceptance create ID missing")?;
        let shown = execute(
            candidate_command(candidate, &root).args(["show", id, "--json"]),
            None,
        )?;
        if shown.exit != 0 {
            return fail("Native acceptance show failed");
        }
        require_equal(
            &ci::decode(shown.stdout.as_bytes())?,
            created,
            "create show",
        )?;
        with_server(candidate, &root, "acceptance-only", |port| {
            let unauthorized = request(port, "GET", "/api/profiles", None, None)?;
            if unauthorized.status != 401 {
                return fail("Native HTTP acceptance failed closed authentication");
            }
            let profiles = request(port, "GET", "/api/profiles", Some("acceptance-only"), None)?;
            if profiles.status != 200
                || profiles
                    .body
                    .as_array()
                    .is_none_or(|p| p.len() != 1 || p[0]["id"] != id)
            {
                return fail("Native HTTP acceptance lost shared-store identity");
            }
            let notes = json!({"notes":"Fixture α 日本語","_rev":profiles.body[0]["_rev"]});
            let changed = request(
                port,
                "PUT",
                &format!("/api/profiles/{id}"),
                Some("acceptance-only"),
                Some(&notes),
            )?;
            if changed.status != 200 || changed.body["notes"] != notes["notes"] {
                return fail("Native HTTP UTF8 replay failed");
            }
            Ok(())
        })?;
        let listed = execute(
            candidate_command(candidate, &root).args(["show", id, "--json"]),
            None,
        )?;
        if listed.exit != 0 || ci::decode(listed.stdout.as_bytes())?["notes"] != "Fixture α 日本語"
        {
            return fail("Native CLI did not observe HTTP replay");
        }
        let resources = guard.finish().inspect_err(|error| {
            if let ResourceFailure::Residual(evidence) = error {
                eprintln!(
                    "Native acceptance resource counts handles_before={} handles_after={} threads_before={} threads_after={}",
                    evidence.before.handles,
                    evidence.after.handles,
                    evidence.before.threads,
                    evidence.after.threads,
                );
            }
        })?;
        Ok(
            json!({"schema":1,"native":true,"cli":true,"http":true,"shared_store":true,"resources":resources}),
        )
    })();
    fixture.finish(result)
}
pub fn command(args: &[std::ffi::OsString]) -> Result<()> {
    match args.first().and_then(|s| s.to_str()) {
        Some("scrapling") if args.len() == 5 => {
            return scrapling::run(
                Path::new(&args[1]),
                Path::new(&args[2]),
                &args[3].to_string_lossy(),
                Path::new(&args[4]),
            );
        }
        Some("owned-run") if args.len() >= 6 && args[4] == "--" => {
            let wall = args[2].to_string_lossy().parse::<f64>()?;
            let idle = args[3].to_string_lossy().parse::<f64>()?;
            if !wall.is_finite() || !idle.is_finite() || wall <= 0.0 || idle <= 0.0 {
                return fail("Owned acceptance requires positive finite wall/idle limits");
            }
            let wall = Duration::try_from_secs_f64(wall)?;
            let idle = Duration::try_from_secs_f64(idle)?;
            let fixture = Fixture::create(Path::new(&args[1]))?;
            let guard = numera_core::ownership::resources::ResourceGuard::new()?;
            let mut child = Command::new(&args[5]);
            child.args(&args[6..]);
            for key in ["TMPDIR", "TEMP", "TMP"] {
                child.env(key, fixture.path());
            }
            let started = Instant::now();
            let output = ci::owned::run(
                fixture.path(),
                &mut child,
                ci::owned::limits(wall, idle, 8 * 1024 * 1024),
            );
            let resources = guard.finish();
            if output.as_ref().is_err_and(|error| {
                error
                    .downcast_ref::<numera_core::ownership::capture::Failure>()
                    .is_some_and(|e| e.kind() == io::ErrorKind::TimedOut)
            }) {
                return finish_timeout(
                    fixture,
                    TimeoutObservation {
                        elapsed: started.elapsed(),
                        silence: idle,
                        wall,
                        idle,
                    },
                    resources,
                    |line| eprintln!("{line}"),
                );
            }
            resources?;
            remove_owned_with(
                fixture.path(),
                |_, _| Ok(()),
                |diagnostic| eprintln!("{diagnostic}"),
            )?;
            let output = output?;
            io::stdout().write_all(&output.command.stdout)?;
            io::stderr().write_all(&output.command.stderr)?;
            if output.command.exit != 0 {
                return fail("Owned acceptance command failed");
            }
            return Ok(());
        }
        Some("phase") if args.len() == 2 => {
            return native_phase(&ci::root(), &args[1].to_string_lossy());
        }
        Some("export-native") if args.len() == 4 => {
            return export_native(
                &args[1].to_string_lossy(),
                Path::new(&args[2]),
                Some(Path::new(&args[3])),
            );
        }
        Some("report") if args.len() == 3 => {
            let expected = ci::decode(&fs::read(&args[1])?)?
                .as_array()
                .ok_or("Required native case inventory is not an array")?
                .iter()
                .map(|v| {
                    v.as_str()
                        .map(str::to_owned)
                        .ok_or("Required native case is not text")
                })
                .collect::<std::result::Result<Vec<_>, _>>()?;
            let mut report = ci::evidence::Current::new(expected)?;
            for line in std::str::from_utf8(&fs::read(&args[2])?)?.lines() {
                report.accept(line);
            }
            return report.verify(0);
        }
        Some("module-report") if args.len() == 2 => {
            let baseline = ci::decode(&fs::read(ci::root().join("docs/rust-test-baseline.json"))?)?;
            let mut expected = BTreeMap::<String, std::collections::BTreeSet<String>>::new();
            for id in baseline["source_test_cases"]["python"]
                .as_array()
                .ok_or("Frozen source inventory missing")?
            {
                let id = id.as_str().ok_or("Source ID is not text")?;
                let (module, case) = id.split_once("::").ok_or("Source ID is unqualified")?;
                let module = Path::new(module)
                    .file_stem()
                    .and_then(|p| p.to_str())
                    .ok_or("Source module is not text")?;
                expected
                    .entry(module.into())
                    .or_default()
                    .insert(case.into());
            }
            let report = ci::decode(&fs::read(&args[1])?)?;
            println!(
                "{}",
                verify_modules(
                    &expected,
                    &report["results"],
                    report["platform"]
                        .as_str()
                        .ok_or("Report platform missing")?
                )?
            );
            return Ok(());
        }
        Some("audit-lock") if args.len() == 3 => {
            let locals = args[2].to_string_lossy();
            let locals = locals.split(',').collect::<Vec<_>>();
            let packages = locked_dependencies(&ci::decode(&fs::read(&args[1])?)?, &locals)?;
            println!(
                "Verified {} pinned third-party package records",
                packages.len()
            );
            return Ok(());
        }
        _ => {}
    }
    if args.len() != 2 {
        return fail(
            "acceptance requires candidate executable and a new retained-fixture directory",
        );
    }
    println!("{}", run(Path::new(&args[0]), Path::new(&args[1]))?);
    Ok(())
}

/// Hosted handoff is append-only and only the consent-selected native Cloak
/// executable is exported. The caller supplies the environment file explicitly.
pub fn export_native(engine: &str, binary: &Path, environment: Option<&Path>) -> Result<()> {
    if engine != "cloak" {
        return Ok(());
    }
    let path = binary.canonicalize()?;
    ci::regular(&path, false)?;
    let value = path.to_str().ok_or("Native browser path is not Unicode")?;
    export_value(value, environment)
}
pub fn export_value(value: &str, environment: Option<&Path>) -> Result<()> {
    if value.chars().any(char::is_control) {
        return fail("Native path has invalid environment characters");
    }
    let environment = environment.ok_or("GitHub environment file is required")?;
    let mut output = fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(environment)?;
    writeln!(output, "CLOAKBROWSER_BINARY_PATH={value}")?;
    output.sync_all()?;
    Ok(())
}
pub fn reject_ignored_library(paths: &[PathBuf]) -> Result<()> {
    let attribute = regex::Regex::new(r#"#\s*\[\s*ignore(?:\s*=\s*"[^"]*")?\s*\]"#)?;
    for path in paths {
        if attribute.is_match(&fs::read_to_string(path)?) {
            return fail("Native library has an unmapped ignored test");
        }
    }
    Ok(())
}
pub fn library_sources(root: &Path) -> Result<Vec<PathBuf>> {
    fn visit(path: &Path, output: &mut Vec<PathBuf>) -> Result<()> {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let path = entry.path();
            let metadata = fs::symlink_metadata(&path)?;
            if metadata.file_type().is_symlink() {
                return fail("Native library source is linked");
            }
            if metadata.is_dir() {
                visit(&path, output)?;
            } else if path.extension().is_some_and(|s| s == "rs") {
                output.push(path);
            }
        }
        Ok(())
    }
    let mut output = Vec::new();
    visit(&root.join("engine-rust/src"), &mut output)?;
    Ok(output)
}
pub fn locked_dependencies(metadata: &Value, local: &[&str]) -> Result<Vec<Value>> {
    let packages = metadata["packages"]
        .as_array()
        .ok_or("Dependency package inventory missing")?;
    let mut found = std::collections::BTreeSet::new();
    let mut result = Vec::new();
    let version = regex::Regex::new(r"^[0-9]+\.[0-9]+\.[0-9]+(?:[-+][A-Za-z0-9.-]+)?$")?;
    for package in packages {
        let name = package["name"].as_str().ok_or("Dependency name missing")?;
        let source = package["source"].as_str();
        if local.contains(&name) && source.is_none() {
            if !found.insert(name.to_owned()) {
                return fail("Local package is duplicated");
            }
            continue;
        }
        if source.is_none_or(|s| !s.starts_with("registry+") && !s.starts_with("git+"))
            || package["version"]
                .as_str()
                .is_none_or(|v| !version.is_match(v))
        {
            return fail("Dependency is not a pinned third-party package");
        }
        result.push(package.clone());
    }
    if found != local.iter().map(|s| (*s).to_owned()).collect() {
        return fail("Exact local distribution inventory is missing");
    }
    Ok(result)
}
pub trait NativePhases {
    fn fetch(&mut self) -> Result<()>;
    fn history(&mut self) -> Result<()>;
    fn build(&mut self) -> Result<()>;
    fn test(&mut self) -> Result<()>;
}
pub fn run_phase(phase: &str, runner: &mut impl NativePhases) -> Result<()> {
    match phase {
        "history" => {
            runner.fetch()?;
            runner.history()
        }
        "build" => runner.build(),
        "test" => runner.test(),
        _ => fail("Native phase must be history,build or test"),
    }
}
struct Native<'a>(&'a Path);
impl NativePhases for Native<'_> {
    fn fetch(&mut self) -> Result<()> {
        let output = ci::capture(
            Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
                .args(["fetch", "--manifest-path"])
                .arg(self.0.join("engine-rust/Cargo.toml"))
                .arg("--locked"),
            Duration::from_secs(300),
            Duration::from_secs(180),
            1_048_576,
        )?;
        if output.exit != 0 {
            return fail("Native dependency fetch failed");
        }
        Ok(())
    }
    fn history(&mut self) -> Result<()> {
        ci::history::native(self.0)
    }
    fn build(&mut self) -> Result<()> {
        reject_ignored_library(&library_sources(self.0)?)?;
        ci::scope::native_phase(self.0, "build")
    }
    fn test(&mut self) -> Result<()> {
        ci::scope::native_phase(self.0, "test")
    }
}
pub fn native_phase(root: &Path, phase: &str) -> Result<()> {
    run_phase(phase, &mut Native(root))
}
