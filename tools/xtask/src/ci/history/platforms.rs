use super::*;

pub fn unix_host(platform: &str, runner: &str, trusted: bool, clean: bool) -> Result<()> {
    if !matches!((platform, runner), ("linux", "Linux") | ("darwin", "macOS")) || !trusted || !clean
    {
        return fail("Desktop historical proof requires exact clean owning hosted Unix source");
    }
    Ok(())
}
pub fn prove_case(root: &Path, case: &Case) -> Result<()> {
    require_hosted(root)?;
    let mut swap = SourceSwap::prepare(root, case, &mut BTreeMap::new())?;
    let result = (|| {
        let manifest = if case.target == "desktop-updater" {
            root.join("desktop/src-tauri/Cargo.toml")
        } else {
            root.join("engine-rust/Cargo.toml")
        };
        let command = || {
            let mut command = Command::new("cargo");
            command
                .arg("test")
                .arg("--manifest-path")
                .arg(&manifest)
                .args(["--locked", "--offline", "--no-default-features"]);
            if case.target == "lib" || case.target == "desktop-updater" {
                command.arg("--lib");
            } else {
                command.arg("--test").arg(&case.target);
            }
            command
                .env("CARGO_INCREMENTAL", "0")
                .env("CARGO_BUILD_JOBS", "2");
            command
        };
        let compiled = capture(
            command().arg("--no-run"),
            Duration::from_secs(900),
            Duration::from_secs(300),
            8 * 1024 * 1024,
        )?;
        if compiled.exit != 0 {
            retain_compile_failure(root, case, &compiled)?;
            return fail("Historical source must compile before named semantic failure proof");
        }
        let output = capture(
            command().args([
                "--",
                &case.test,
                "--exact",
                "--test-threads=1",
                "--color=never",
            ]),
            Duration::from_secs(180),
            Duration::from_secs(90),
            8 * 1024 * 1024,
        )?;
        let mut evidence = super::super::evidence::Failure::new(&case.test, &case.symptom);
        for bytes in [&output.stdout, &output.stderr] {
            for line in std::str::from_utf8(bytes)?.lines() {
                evidence.accept(line);
            }
        }
        evidence.verify(output.exit)
    })();
    let restoration = swap.restore();
    restoration?;
    result
}
pub fn desktop_case() -> Case {
    Case {
        target: "desktop-updater".into(),
        test: "updates::tests::rollback_preserves_an_occupied_recovery_destination".into(),
        symptom: "Rollback overwrote an occupied recovery destination".into(),
        commit: "09d6fd84b0cbe0c9214cf9bb3471598b8b748507".into(),
        files: BTreeMap::from([(
            "desktop/src-tauri/src/updates/files.rs".into(),
            "10c24cb52eb6ec786584772b6359b865d9060e3827edbada9f8754e846482bc3".into(),
        )]),
        companions: BTreeMap::new(),
        platform: None,
    }
}
pub fn desktop(root: &Path) -> Result<()> {
    let runner = std::env::var("RUNNER_OS").unwrap_or_default();
    if !matches!(
        (std::env::consts::OS, runner.as_str()),
        ("linux", "Linux") | ("macos", "macOS")
    ) {
        return fail("Desktop historical proof requires its owning hosted Unix platform");
    }
    prove_case(root, &desktop_case())
}
pub fn macos_host(actions: &str, repository: &str, runner: &str, system: &str) -> Result<()> {
    if actions != "true"
        || repository != "KiaroSama/Numera-Browser"
        || runner != "macOS"
        || system != "darwin"
    {
        return fail("Native ownership acceptance requires its owning hosted macOS job");
    }
    Ok(())
}
pub const MACOS_CURRENT: &[&str] = &[
    "ownership::macos::tests::macos_public_group_observation_retains_every_uncertain_claim",
    "ownership::macos::tests::macos_group_growth_is_bounded_and_never_calls_truncation_empty",
    "ownership::macos::tests::macos_public_identity_distinguishes_absence_from_observation_failure",
    "ownership::macos::tests::macos_birth_identity_refuses_malformed_records_and_reused_tokens",
];
pub fn macos_plan(root: &Path, phase: &str) -> Result<Vec<Vec<String>>> {
    let base = vec![
        "cargo".into(),
        "test".into(),
        "--manifest-path".into(),
        root.join("engine-rust/Cargo.toml")
            .to_string_lossy()
            .into_owned(),
        "--locked".into(),
    ];
    if phase == "build" {
        let mut fetch = base.clone();
        fetch[1] = "fetch".into();
        let mut compile = base;
        compile.extend(
            [
                "--lib",
                "--test",
                "ownership_identity_parity",
                "--test",
                "ownership_tree_parity",
                "--no-run",
            ]
            .map(str::to_owned),
        );
        Ok(vec![fetch, compile])
    } else if phase == "test" {
        let mut result = Vec::new();
        let mut current = base.clone();
        current.extend(
            [
                "--lib",
                "--",
                "ownership::macos::tests::",
                "--test-threads=2",
                "--color=never",
            ]
            .map(str::to_owned),
        );
        result.push(current);
        for _ in 0..4 {
            let mut command = base.clone();
            command.extend(
                [
                    "--test",
                    "ownership_identity_parity",
                    "--",
                    "native_birth_token_matches_original_runtime_for_the_same_live_process",
                    "--exact",
                    "--test-threads=1",
                    "--color=never",
                ]
                .map(str::to_owned),
            );
            result.push(command);
        }
        let mut tree = base;
        tree.extend(
            [
                "--test",
                "ownership_tree_parity",
                "--",
                "native_owned_tree_contains_descendants_before_their_first_capability",
                "--exact",
                "--test-threads=1",
                "--color=never",
            ]
            .map(str::to_owned),
        );
        result.push(tree);
        Ok(result)
    } else {
        fail("Unknown macOS ownership acceptance phase")
    }
}
pub fn macos(root: &Path, phase: &str) -> Result<()> {
    macos_host(
        &std::env::var("GITHUB_ACTIONS").unwrap_or_default(),
        &std::env::var("GITHUB_REPOSITORY").unwrap_or_default(),
        &std::env::var("RUNNER_OS").unwrap_or_default(),
        if cfg!(target_os = "macos") {
            "darwin"
        } else {
            std::env::consts::OS
        },
    )?;
    require_hosted(root)?;
    for (index, argv) in macos_plan(root, phase)?.iter().enumerate() {
        let mut command = Command::new(&argv[0]);
        command.args(&argv[1..]).env("CARGO_BUILD_JOBS", "2");
        if phase == "test" && (1..=4).contains(&index) {
            let locales = [
                ("C", "UTC"),
                ("en_US.UTF-8", "UTC"),
                ("en_US.UTF-8", "America/Los_Angeles"),
                ("numera_invalid_locale", "UTC"),
            ];
            let (locale, timezone) = locales[index - 1];
            command.env("LC_ALL", locale).env("TZ", timezone);
        }
        let output = capture(
            &mut command,
            Duration::from_secs(if phase == "build" { 900 } else { 600 }),
            Duration::from_secs(if phase == "build" { 300 } else { 120 }),
            8 * 1024 * 1024,
        )?;
        if output.exit != 0 {
            return fail("Native macOS ownership acceptance failed");
        }
        if phase == "build" && index == 0 {
            // Keep the Mac primaries outside the canonical99 registry while
            // sharing cold compiler, named-negative and restored-positive
            // verification and truthful source/caller adaptation receipts.
            for case in macos_cases() {
                // Each Mac primary must cold-compile, even though both target lib.
                prove_cases_with(
                    root,
                    &[case],
                    "darwin",
                    &mut BTreeMap::new(),
                    |compile, _, command| {
                        super::super::owned::run(root, command, proof_limits(compile))
                    },
                )?;
            }
        }
        if phase == "test" {
            let names = if index == 0 {
                MACOS_CURRENT.iter().map(|name| (*name).into()).collect()
            } else {
                vec![if index == 5 {
                    "native_owned_tree_contains_descendants_before_their_first_capability".into()
                } else {
                    "native_birth_token_matches_original_runtime_for_the_same_live_process".into()
                }]
            };
            let mut evidence = super::super::evidence::Current::new(names)?;
            for line in std::str::from_utf8(&output.stdout)?.lines() {
                evidence.accept(line);
            }
            evidence.verify(output.exit)?;
        }
    }
    Ok(())
}
pub fn macos_cases() -> Vec<Case> {
    [("ownership::macos::tests::macos_public_identity_distinguishes_absence_from_observation_failure","macOS process identity differs","engine-rust/src/ownership/identity.rs","c5f41e97c748c392ac896dd835bb4d13bef3d92ceefa6240e106538672b44f56"),("ownership::macos::tests::macos_public_group_observation_retains_every_uncertain_claim","macOS group uncertainty differs","engine-rust/src/ownership/tree.rs","201260e01da09fea13951ba61ab0265faa68499554d4cfefaf712a179dc8b36b")].into_iter().map(|(test,symptom,path,hash)|Case{target:"lib".into(),test:test.into(),symptom:symptom.into(),commit:"897caadef85053d6d74896e901fc9a21f7baa6dd".into(),files:BTreeMap::from([(path.into(),hash.into())]),companions:BTreeMap::new(),platform:Some("darwin".into())}).collect()
}

pub fn validate_cached_source(path: &Path, expected: &str) -> Result<()> {
    regular(path, false)?;
    if digest(path)? != expected {
        return fail("Historical reused source integrity differs");
    }
    Ok(())
}
pub fn explicit_cases(cases: &[Case], platform: &str, clean: bool) -> Result<()> {
    if cases.is_empty()
        || !clean
        || cases
            .iter()
            .any(|case| case.platform.as_deref() != Some(platform))
    {
        return fail("Explicit historical proof cases must match the exact clean owning platform");
    }
    for case in cases {
        case_sources(case)?;
    }
    Ok(())
}
/// Preserve previous timing bytes before admitting a fresh compiler proof. A
/// failed rename or uncertain path never advertises previous evidence as new.
pub struct Timings {
    pub directory: PathBuf,
    pub previous: Option<PathBuf>,
}
impl Timings {
    pub fn prepare(root: &Path, temporary: &Path) -> Result<Self> {
        Self::prepare_with(root, temporary, |from, to| {
            fs::rename(from, to)?;
            Ok(())
        })
    }
    pub fn prepare_with(
        root: &Path,
        temporary: &Path,
        mut rename: impl FnMut(&Path, &Path) -> Result<()>,
    ) -> Result<Self> {
        Self::prepare_checked(
            root,
            temporary,
            |from, to| rename(from, to),
            |path| {
                regular(path, true)?;
                Ok(())
            },
        )
    }
    pub fn prepare_checked(
        root: &Path,
        temporary: &Path,
        mut rename: impl FnMut(&Path, &Path) -> Result<()>,
        mut check: impl FnMut(&Path) -> Result<()>,
    ) -> Result<Self> {
        let directory = root.join("engine-rust/target/cargo-timings");
        let previous = if directory.try_exists()? {
            check(&directory)?;
            fs::create_dir_all(temporary)?;
            let mut holder = None;
            for index in 0..1000 {
                let candidate = temporary.join(format!(
                    "native-history-timings-{}-{index}",
                    std::process::id()
                ));
                match fs::create_dir(&candidate) {
                    Ok(()) => {
                        holder = Some(candidate);
                        break;
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => (),
                    Err(error) => return Err(error.into()),
                }
            }
            let holder = holder.ok_or("Historical timing retention namespace exhausted")?;
            let previous = holder.join("previous");
            rename(&directory, &previous)?;
            Some(previous)
        } else {
            None
        };
        Ok(Self {
            directory,
            previous,
        })
    }
    pub fn publish(&self, output: &Path) -> Result<()> {
        use std::io::Write;
        if self.directory.try_exists()? {
            regular(&self.directory, true)?;
            regular(&self.directory.join("cargo-timing.html"), false)?;
            let mut output = fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(output)?;
            writeln!(output, "timings_ready=true")?;
            output.sync_all()?;
        }
        Ok(())
    }
}
