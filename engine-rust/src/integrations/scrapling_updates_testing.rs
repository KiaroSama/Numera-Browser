use super::*;

pub const VERSION: &str = super::VERSION;
pub const WHEEL: &str = super::WHEEL;
pub const SHA256: &str = super::SHA256;

pub fn install_requirements() -> io::Result<String> {
    provenance::install_requirements()
}

pub fn provenance(
    report: &[u8],
    inspection: &[u8],
    wheel: &Path,
    source: &str,
) -> io::Result<Value> {
    serde_json::to_value(super::provenance::validate(
        report,
        inspection,
        wheel,
        source,
        "system_path",
    )?)
    .map_err(io::Error::other)
}

pub fn validate_generation_id(id: &str) -> io::Result<()> {
    super::validate_generation_id(id)
}

pub fn interpreter(dir: &Path) -> PathBuf {
    super::interpreter(dir)
}

pub fn needs_install(root: &Path, manifest: &ScraplingManifest) -> bool {
    super::needs_install(root, manifest)
}

pub fn checked_activation(
    root: &Path,
    manifest: &ScraplingManifest,
    entry: RuntimeEntry,
    check: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<ScraplingManifest> {
    super::checked_activation(root, manifest, entry, |runtime| check(&runtime.python))
}

pub fn status(root: &Path) -> io::Result<Value> {
    super::status(root)
}

pub struct PinnedRuntime(super::Runtime);

impl PinnedRuntime {
    pub fn python(&self) -> &Path {
        &self.0.python
    }
}

pub fn directory(root: &Path) -> PathBuf {
    super::directory(root)
}

pub fn set_generations(state: &mut ScraplingManifest, active: &str, previous: Option<&str>) {
    state.active_generation = Some(active.into());
    state.previous_generation = previous.map(str::to_owned);
}

pub fn active_generation(state: &ScraplingManifest) -> Option<&str> {
    state.active_generation.as_deref()
}

pub fn read(root: &Path) -> io::Result<ScraplingManifest> {
    super::read(root)
}

pub fn save(root: &Path, state: &ScraplingManifest) -> io::Result<()> {
    super::save(root, state)
}

pub fn runtime(
    root: &Path,
    state: &ScraplingManifest,
    generation: &str,
) -> io::Result<PinnedRuntime> {
    super::runtime(root, state, generation).map(PinnedRuntime)
}

pub fn rollback(root: &Path, pinned: &PinnedRuntime) -> io::Result<()> {
    super::rollback(root, &pinned.0)
}

pub fn process_metadata(
    state: &mut ScraplingManifest,
    response: io::Result<Vec<u8>>,
) -> io::Result<Option<reqwest::Url>> {
    super::process_metadata(state, response)
}

pub fn candidate(body: &Value) -> Result<reqwest::Url, &'static str> {
    super::candidate(body)
}

pub fn verify_bootstrap(output: io::Result<Vec<u8>>) -> io::Result<()> {
    install::verify_bootstrap(output)
}

pub fn apply_with(
    root: &Path,
    automatic: bool,
    cancelled: impl FnMut() -> bool,
    fetch: impl FnMut(&str, usize) -> io::Result<Vec<u8>>,
    install: impl FnOnce(
        &Path,
        &reqwest::Url,
        &mut dyn FnMut() -> bool,
    ) -> io::Result<(RuntimeEntry, Staging)>,
    mut parser_check: impl FnMut(&Path, &mut dyn FnMut() -> bool) -> io::Result<()>,
) -> io::Result<Value> {
    super::install_if_with(
        root,
        automatic,
        cancelled,
        fetch,
        install,
        |runtime, cancelled| parser_check(&runtime.python, cancelled),
    )
}

pub fn prerequisite_failure(error: &io::Error) -> Option<&'static str> {
    super::install::prerequisite_failure(error)
}

pub fn fetch(url: &str, limit: usize) -> io::Result<Vec<u8>> {
    super::install::fetch(url, limit)
}

pub fn install_runtime(root: &Path, url: &str, cancelled: impl FnMut() -> bool) -> io::Result<()> {
    let parsed = reqwest::Url::parse(url).map_err(io::Error::other)?;
    super::install::install(root, &parsed, cancelled).map(|_| ())
}

pub fn parser_check_path(python: PathBuf, cancelled: impl FnMut() -> bool) -> io::Result<()> {
    let prov: provenance::Provenance = serde_json::from_value(json!({
        "schema_version": 1,
        "captured_at_utc": "2026-01-01T00:00:00Z",
        "requirements_sha256": "0".repeat(64),
        "worker_sha256": "0".repeat(64),
        "python": {
            "version": "3.13.0",
            "implementation": "CPython",
            "cache_tag": "cpython-313",
            "abi": "cp313",
            "interpreter_platform": "linux-x86_64",
            "supported_build": true,
            "system": "Linux",
            "machine": "x86_64",
            "executable_sha256": "0".repeat(64),
        },
        "bootstrap_tools": {},
        "dependencies": [],
        "scrapling_version": VERSION,
        "platform": "linux",
        "arch": "x86_64",
        "python_implementation": "CPython",
        "python_version": "3.13.0",
        "python_abi": "cp313",
        "python_executable_source": "system_path",
        "packages": [],
        "fetchers_available": false,
    }))
    .map_err(io::Error::other)?;
    let runtime = super::Runtime {
        version: VERSION.into(),
        python,
        generation: "gen-test".into(),
        provenance: prov,
    };
    super::install::parser_check(&runtime, cancelled)
}
