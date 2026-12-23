//! Exact historical source ownership and named semantic failure evidence.
use super::{Result, canonical_sha, capture, digest, fail, git, regular};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};
mod platforms;
mod swap;
pub use platforms::{
    MACOS_CURRENT, Timings, desktop, desktop_case, explicit_cases, macos, macos_cases, macos_host,
    macos_plan, prove_case, unix_host, validate_cached_source,
};
pub use swap::{SourceSwap, case_sources, swapped};
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub commit: String,
    pub sha256: String,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Case {
    pub target: String,
    pub test: String,
    pub symptom: String,
    pub commit: String,
    pub files: BTreeMap<String, String>,
    #[serde(default)]
    pub companions: BTreeMap<String, Source>,
    #[serde(default)]
    pub platform: Option<String>,
}
#[derive(Deserialize)]
pub struct Registry {
    pub base: Vec<Case>,
    pub current: Vec<Case>,
    pub storage_sources: BTreeMap<String, String>,
    pub storage_commit: String,
    pub settings_sources: BTreeMap<String, String>,
    pub settings_commit: String,
    pub added_settings: Vec<Case>,
    pub expected: Vec<Case>,
}
impl Registry {
    pub fn read() -> Result<Self> {
        Ok(serde_json::from_str(include_str!("history-cases.json"))?)
    }
    pub fn storage(&self) -> Vec<Case> {
        let mut cases = self.base.clone();
        for case in &mut cases {
            fill_companions(
                case,
                &self.storage_sources,
                &self.storage_commit,
                &self.storage_sources,
            );
        }
        cases.push(Case{target:"repo_parity".into(),test:"settings_errors::storage_settings_errors_match_original_lazy_reads_and_preserve_bytes".into(),symptom:"Storage settings admission differs".into(),commit:self.storage_commit.clone(),files:self.storage_sources.clone(),companions:BTreeMap::new(),platform:None});
        cases
    }
    pub fn settings(&self) -> Vec<Case> {
        let mut cases = self.storage();
        for case in &mut cases {
            fill_companions(
                case,
                &self.settings_sources,
                &self.settings_commit,
                &self.storage_sources,
            );
        }
        cases.extend(self.added_settings.clone());
        cases
    }
    pub fn extension(&self) -> Vec<Case> {
        let mut cases = self.settings();
        for case in &mut cases {
            if case
                .files
                .contains_key("engine-rust/src/storage/extensions.rs")
                && !case
                    .files
                    .contains_key("engine-rust/src/http/extension_routes.rs")
            {
                case.companions
                    .entry("engine-rust/src/http/extension_routes.rs".into())
                    .or_insert(Source {
                        commit: "edca9d09805ccdc2d29735c8977a4354c71223b7".into(),
                        sha256: "d6624367937929bd0e719243925d12a94787382525c01c0717e58e916dea2ac2"
                            .into(),
                    });
            }
        }
        cases
    }
    pub fn cases(&self) -> Result<Vec<Case>> {
        let mut cases = self.extension();
        cases.extend(self.current.clone());
        for case in &cases {
            case_sources(case)?;
        }
        if cases != self.expected {
            return fail(
                "Historical registry coherence differs from its reviewed source identities",
            );
        }
        Ok(cases)
    }
}
fn fill_companions(
    case: &mut Case,
    sources: &BTreeMap<String, String>,
    commit: &str,
    related: &BTreeMap<String, String>,
) {
    if case
        .files
        .keys()
        .chain(case.companions.keys())
        .any(|name| sources.contains_key(name) || related.contains_key(name))
    {
        for (name, hash) in sources {
            if !case.files.contains_key(name) {
                case.companions.entry(name.clone()).or_insert(Source {
                    commit: commit.into(),
                    sha256: hash.clone(),
                });
            }
        }
    }
}
pub fn proof_command(root: &Path, case: &Case, compile: bool, platform: &str) -> Command {
    let manifest = if case.target == "desktop-updater" {
        root.join("desktop/src-tauri/Cargo.toml")
    } else {
        root.join("engine-rust/Cargo.toml")
    };
    let mut command = Command::new("cargo");
    if platform == "win32" {
        // VsDevCmd's documented telemetry gate; ownership remains strict for
        // every process, including any helper started by another tool path.
        command.env("VSCMD_SKIP_SENDTELEMETRY", "1");
    }
    command
        .arg("test")
        .arg("--manifest-path")
        .arg(manifest)
        .args([
            "--locked",
            "--offline",
            "--no-default-features",
            "--config",
            "profile.dev.package.numera-core.opt-level=0",
            "--timings",
        ]);
    if !compile && platform == "win32" {
        command.arg("--message-format=json");
        super::compiler::configure(&mut command, true);
    }
    // This native HTTP fixture's clock seam is explicitly feature-gated in
    // its Cargo target. It does not enable an application or SDK default.
    if ["profile_read_parity", "first_run_failure"].contains(&case.target.as_str()) {
        command.args(["--features", "test-support"]);
    }
    if case.target == "lib" || case.target == "desktop-updater" {
        command.arg("--lib");
    } else {
        command.arg("--test").arg(&case.target);
    }
    if compile {
        command.arg("--no-run");
    } else {
        command.args([
            "--",
            &case.test,
            "--exact",
            "--test-threads=1",
            "--color=never",
        ]);
    }
    command
        .env("CARGO_INCREMENTAL", "0")
        .env("CARGO_BUILD_JOBS", "2")
        .env_remove("NUMERA_UPDATE_ACTIVATION");
    command
}
/// The same finite source-mutation boundary serves actual historical proof and
/// typed compiler/launcher fault controls. Input bytes are cached only within
/// one invocation, while every case still executes its named semantic proof.
pub fn prove_cases_with(
    root: &Path,
    cases: &[Case],
    platform: &str,
    inputs: &mut BTreeMap<(String, String, String), Vec<u8>>,
    execute: impl FnMut(bool, &Case, &mut Command) -> Result<super::owned::Output>,
) -> Result<()> {
    prove_cases_with_cleanup(root, cases, platform, inputs, execute, |seen| {
        super::compiler::sanitize(root, seen)
    })
}
/// Actual proof execution with an explicit cache-I/O dependency. A cleanup fault
/// cannot replace the original launch error or named semantic-proof failure.
struct CacheCleanup<
    'a,
    F: FnMut(&mut super::compiler::Seen) -> std::result::Result<u64, super::compiler::CacheError>,
> {
    cleanup: &'a mut F,
    seen: &'a mut super::compiler::Seen,
    pending: bool,
}
impl<F: FnMut(&mut super::compiler::Seen) -> std::result::Result<u64, super::compiler::CacheError>>
    CacheCleanup<'_, F>
{
    fn run(&mut self) -> std::result::Result<u64, super::compiler::CacheError> {
        self.pending = false;
        (self.cleanup)(self.seen)
    }
}
impl<F: FnMut(&mut super::compiler::Seen) -> std::result::Result<u64, super::compiler::CacheError>>
    Drop for CacheCleanup<'_, F>
{
    fn drop(&mut self) {
        if self.pending
            && let Err(error) = self.run()
        {
            eprintln!(
                "Historical compiler status=cache-cleanup-failed cause={} errno={} winerror={}",
                error.cause, error.errno, error.winerror
            );
        }
    }
}
pub fn prove_cases_with_cleanup(
    root: &Path,
    cases: &[Case],
    platform: &str,
    inputs: &mut BTreeMap<(String, String, String), Vec<u8>>,
    mut execute: impl FnMut(bool, &Case, &mut Command) -> Result<super::owned::Output>,
    mut cleanup: impl FnMut(
        &mut super::compiler::Seen,
    ) -> std::result::Result<u64, super::compiler::CacheError>,
) -> Result<()> {
    let selected = cases
        .iter()
        .filter(|case| {
            case.platform
                .as_deref()
                .is_none_or(|selected| selected == platform)
        })
        .collect::<Vec<_>>();
    if selected.is_empty() {
        return fail("Historical proof selected no owning platform cases");
    }
    let mut warmed = std::collections::BTreeSet::new();
    let mut seen = super::compiler::Seen::new();
    for (index, case) in selected.into_iter().enumerate() {
        let mut swap = SourceSwap::prepare(root, case, inputs)?;
        let mut negative_exit = None;
        let result = (|| -> Result<()> {
            if warmed.insert(case.target.clone()) {
                let output = execute(true, case, &mut proof_command(root, case, true, platform))?;
                if output.command.exit != 0 {
                    retain_compile_failure(root, case, &output.command)?;
                    return fail(
                        "Historical source must compile before named semantic failure proof",
                    );
                }
            }
            let enabled = platform == "win32";
            // Loaded Cargo caches are sanitized before a traced proof can replay
            // them; the second pass remains mandatory on every proof outcome.
            let before = if enabled { cleanup(&mut seen) } else { Ok(0) };
            let scope = super::compiler::Scope::new(root, index, enabled);
            let mut after_guard = CacheCleanup {
                cleanup: &mut cleanup,
                seen: &mut seen,
                pending: enabled,
            };
            let proof = (|| -> Result<()> {
                let output = execute(false, case, &mut proof_command(root, case, false, platform))?;
                negative_exit = Some(output.command.exit);
                scope.captured(&output.command.stdout, &output.command.stderr);
                let mut evidence = super::history_callers::negative_evidence(case);
                // Libtest writes the ordered verdict to stdout. Cargo may
                // concurrently emit stderr diagnostics between its lines.
                for line in std::str::from_utf8(&output.command.stdout)?.lines() {
                    evidence.accept(line);
                }
                let result = evidence.verify(output.command.exit);
                if result.is_err() {
                    retain_semantic_failure(root, case, "proof", &output.command);
                }
                result
            })();
            let after = if enabled { after_guard.run() } else { Ok(0) };
            drop(after_guard);
            let cleaned = match (before, after) {
                (Err(error), _) | (_, Err(error)) => Err(error),
                (Ok(before), Ok(after)) => Ok(before + after),
            };
            let (proof, events) = scope.finish(proof, cleaned);
            for event in events {
                eprintln!("{event}");
            }
            proof
        })();
        swap.restore()?;
        result?;
        let macos_case = macos_cases().contains(case);
        if !swap.adaptations.is_empty() || macos_case {
            let output = execute(false, case, &mut proof_command(root, case, false, platform))?;
            let mut evidence = super::evidence::Current::new([case.test.clone()])?;
            for line in std::str::from_utf8(&output.command.stdout)?.lines() {
                evidence.accept(line);
            }
            if let Err(error) = evidence.verify(output.command.exit) {
                retain_semantic_failure(root, case, "restored", &output.command);
                return Err(error);
            }
            for receipt in &mut swap.adaptations {
                receipt["negative_exit"] = serde_json::json!(negative_exit);
                receipt["restored_exit"] = serde_json::json!(output.command.exit);
                receipt["status"] = "named-negative-and-restored-positive-verified".into();
            }
            swap.publish_adaptations(root, case)?;
            if macos_case {
                let directory = root.join("build/history");
                fs::create_dir_all(&directory)?;
                let path = directory.join(format!(
                    "macos-proof-{}.json",
                    super::sha(format!("{}:{}:{}", case.commit, case.target, case.test).as_bytes())
                ));
                fs::write(
                    &path,
                    serde_json::to_vec_pretty(&serde_json::json!({
                        "schema":1,"mode":"owning-host-macos-history-proof","platform":"darwin",
                        "target":case.target,"test":case.test,"primary_source_commit":case.commit,
                        "selected_sources":case.files,"literal_selected_source_bytes":true,
                        "assertion_source_sha256":super::digest(&root.join("engine-rust/src/ownership/macos_tests.rs"))?,
                        "compile_exit":0,"negative_exit":negative_exit,"restored_exit":output.command.exit,
                        "sources_byte_restored":true,"status":"named-negative-and-restored-positive-verified",
                        "caller_adaptations":swap.adaptations
                    }))?,
                )?;
                eprintln!("Verified actual macOS historical proof: {}", path.display());
            }
        }
    }
    Ok(())
}
fn retain_semantic_failure(
    root: &Path,
    case: &Case,
    stage: &str,
    output: &numera_core::ownership::capture::Output,
) {
    let path = root.join("build/history").join(format!(
        "{stage}-{}.log",
        super::sha(format!("{}:{}", case.target, case.test).as_bytes())
    ));
    // A warmed target can still compile a different selected snapshot during
    // its test command. Retain its actual compiler/libtest transcript before
    // rejecting the result, rather than hiding an ABI error behind a verdict.
    match super::evidence::retain_test_diagnostics(&path, &output.stdout, &output.stderr) {
        Ok(_) => eprintln!(
            "Historical {stage} rejected: {}::{} exit={}; retained diagnostic: {}",
            case.target,
            case.test,
            output.exit,
            path.display()
        ),
        Err(_) => eprintln!(
            "Historical {stage} diagnostic could not be retained; the original proof failure remains fatal"
        ),
    }
}

fn retain_compile_failure(
    root: &Path,
    case: &Case,
    output: &numera_core::ownership::capture::Output,
) -> Result<()> {
    let path = root.join("build/history").join(format!(
        "compile-{}.log",
        super::sha(format!("{}:{}", case.target, case.test).as_bytes())
    ));
    let (stdout, stderr) =
        super::evidence::retain_test_diagnostics(&path, &output.stdout, &output.stderr)?;
    for (name, text) in [("stdout", stdout), ("stderr", stderr)] {
        let mut first = text.len().saturating_sub(16 * 1024);
        while !text.is_char_boundary(first) {
            first += 1;
        }
        eprintln!(
            "Historical compile {name} (exit={}):\n{}",
            output.exit,
            &text[first..]
        );
    }
    eprintln!(
        "Retained historical compile diagnostics: {}",
        path.display()
    );
    Ok(())
}

pub fn proof_limits(compile: bool) -> numera_core::ownership::capture::Limits {
    super::owned::limits(
        Duration::from_secs(if compile { 900 } else { 180 }),
        Duration::from_secs(if compile { 300 } else { 90 }),
        8 * 1024 * 1024,
    )
}
pub fn native(root: &Path) -> Result<()> {
    require_hosted(root)?;
    let workflow = super::workflow::parse(&fs::read_to_string(
        root.join(".github/workflows/native-ci.yml"),
    )?)?;
    workflow_contract(&workflow)?;
    let registry = Registry::read()?;
    let cases = registry.cases()?;
    let temporary = std::env::var_os("NUMERA_TEST_TEMP")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join(".ci-work/native-history"));
    let timings = Timings::prepare(root, &temporary)?;
    let result = prove_cases_with(
        root,
        &cases,
        if cfg!(windows) {
            "win32"
        } else if cfg!(target_os = "macos") {
            "darwin"
        } else {
            std::env::consts::OS
        },
        &mut BTreeMap::new(),
        |compile, _, command| super::owned::run(root, command, proof_limits(compile)),
    );
    if let Some(output) = std::env::var_os("GITHUB_OUTPUT") {
        let published = timings.publish(Path::new(&output));
        if result.is_ok() {
            published?;
        }
    }
    result
}

/// Both owning hosts are necessary: 91 shared controls plus six Linux-only
/// and two Windows-only controls form 99 distinct historical cases.
pub fn workflow_contract(workflow: &serde_json::Value) -> Result<()> {
    let job = &workflow["jobs"]["history"];
    if job["runs-on"] != "${{ matrix.os }}"
        || job["strategy"]
            != serde_json::json!({"fail-fast":false,"matrix":{"os":["ubuntu-24.04","windows-latest"]}})
        || job["needs"] != "coverage"
        || job["timeout-minutes"] != 90
    {
        return fail(
            "Historical controls require both owning platforms without fail-fast cancellation",
        );
    }
    let steps = &job["steps"];
    super::compiler::cache_policy(steps)?;
    let fetch = super::workflow::step_once(
        steps,
        "cargo fetch --manifest-path engine-rust/Cargo.toml --locked",
        true,
    )?;
    let proof = super::workflow::step_once(steps, "ci native-history", true)?;
    if fetch >= proof {
        return fail("Historical mutation must follow explicit native dependency acquisition");
    }
    let artifact = steps
        .as_array()
        .ok_or("Historical steps missing")?
        .iter()
        .find(|step| step["name"] == "Preserve actual historical compiler diagnostics")
        .ok_or("Historical failure artifact missing")?;
    let paths = artifact["with"]["path"]
        .as_str()
        .ok_or("Historical artifact paths missing")?;
    if artifact["if"] != "failure()"
        || [
            "build/history/",
            "build/owned-command-failure-*.log",
            "build/owned-members-*.json",
            ".ci-work/logs/ci-owned_*.log",
        ]
        .iter()
        .any(|path| !paths.lines().any(|line| line == *path))
    {
        return fail(
            "Historical failures must retain actual compiler and owned-process diagnostics",
        );
    }
    let mut counts = [0usize; 3];
    for case in Registry::read()?.cases()? {
        counts[match case.platform.as_deref() {
            None => 0,
            Some("linux") => 1,
            Some("win32") => 2,
            _ => return fail("Unreviewed historical owning platform"),
        }] += 1;
    }
    if counts != [91, 6, 2] {
        return fail("Original historical platform inventory differs");
    }
    Ok(())
}
pub fn hosted_identity(actions: &str, repository: &str, sha: &str, head: &str) -> Result<()> {
    if actions != "true"
        || repository != "KiaroSama/Numera-Browser"
        || !canonical_sha(sha)
        || head.trim() != sha
    {
        return fail("Historical regression execution requires the exact owning hosted source");
    }
    Ok(())
}
pub fn require_hosted(root: &Path) -> Result<String> {
    let sha = std::env::var("GITHUB_SHA").unwrap_or_default();
    let head = git(root, &["rev-parse", "HEAD"])?;
    hosted_clean(
        &std::env::var("GITHUB_ACTIONS").unwrap_or_default(),
        &std::env::var("GITHUB_REPOSITORY").unwrap_or_default(),
        &sha,
        std::str::from_utf8(&head)?,
        git(root, &["diff", "--exit-code", "HEAD"]).is_ok(),
    )?;
    Ok(sha)
}
pub fn hosted_clean(
    actions: &str,
    repository: &str,
    sha: &str,
    head: &str,
    clean: bool,
) -> Result<()> {
    hosted_identity(actions, repository, sha, head)?;
    if !clean {
        return fail("Historical regression execution requires clean reviewed sources");
    }
    Ok(())
}
