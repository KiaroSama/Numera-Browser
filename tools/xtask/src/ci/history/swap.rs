use super::*;

pub fn case_sources(case: &Case) -> Result<BTreeMap<String, Source>> {
    if case.files.is_empty()
        || !canonical_sha(&case.commit)
        || case.test.is_empty()
        || case.symptom.is_empty()
    {
        return fail("Historical source case is incomplete");
    }
    let mut sources = BTreeMap::new();
    for (path, hash) in &case.files {
        sources.insert(
            path.clone(),
            Source {
                commit: case.commit.clone(),
                sha256: hash.clone(),
            },
        );
    }
    for (path, source) in &case.companions {
        if sources.insert(path.clone(), source.clone()).is_some() {
            return fail("Historical selected defect and companion overlap");
        }
    }
    for (path, source) in &sources {
        super::super::release::public_path(path, false)?;
        if !canonical_sha(&source.commit)
            || source.sha256.len() != 64
            || !source.sha256.bytes().all(|byte| byte.is_ascii_hexdigit())
        {
            return fail("Historical source identity is invalid");
        }
    }
    Ok(sources)
}
pub struct SourceSwap {
    originals: BTreeMap<PathBuf, Vec<u8>>,
    pub(super) adaptations: Vec<serde_json::Value>,
    restored: bool,
}
impl SourceSwap {
    pub fn prepare(
        root: &Path,
        case: &Case,
        inputs: &mut BTreeMap<(String, String, String), Vec<u8>>,
    ) -> Result<Self> {
        Self::prepare_with(root, case, inputs, |commit, name| {
            git(root, &["show", &format!("{commit}:{name}")])
        })
    }
    pub fn prepare_with(
        root: &Path,
        case: &Case,
        inputs: &mut BTreeMap<(String, String, String), Vec<u8>>,
        read: impl FnMut(&str, &str) -> Result<Vec<u8>>,
    ) -> Result<Self> {
        Self::prepare_checked(root, case, inputs, read, |path| {
            regular(path, false)?;
            Ok(())
        })
    }
    pub fn prepare_checked(
        root: &Path,
        case: &Case,
        inputs: &mut BTreeMap<(String, String, String), Vec<u8>>,
        mut read: impl FnMut(&str, &str) -> Result<Vec<u8>>,
        mut check: impl FnMut(&Path) -> Result<()>,
    ) -> Result<Self> {
        let mut originals = BTreeMap::new();
        let mut replacements = BTreeMap::new();
        let mut adaptations = Vec::new();
        for (name, source) in case_sources(case)? {
            let key = (source.commit.clone(), name.clone(), source.sha256.clone());
            let bytes = match inputs.get(&key) {
                Some(bytes) => bytes.clone(),
                None => read(&source.commit, &name)?,
            };
            if bytes.len() > 32768
                || super::super::sha(&bytes) != source.sha256
                || std::str::from_utf8(&bytes).is_err()
            {
                return fail("Historical regression source integrity differs");
            }
            let path = root.join(&name);
            check(&path)?;
            let current = fs::read(&path)?;
            let adaptation =
                super::super::history_compat::replacement(case, &name, &source, &current)?
                    .or(super::super::history_compat::fixture_replacement(
                        root, case, &name, &source, &current, &bytes,
                    )?)
                    .or(super::super::history_compat::companion_replacement(
                        case, &name, &source, &bytes,
                    )?);
            let replacement = match adaptation {
                Some(mut replacement) => {
                    let assertion = root.join(format!("engine-rust/tests/{}.rs", case.target));
                    if assertion.is_file() {
                        replacement.receipt["assertion_source_sha256"] =
                            super::super::digest(&assertion)?.into();
                    }
                    adaptations.push(replacement.receipt);
                    replacement.bytes
                }
                None => bytes.clone(),
            };
            originals.insert(path.clone(), current);
            replacements.insert(path, replacement);
            inputs.insert(key, bytes);
        }
        for (name, replacement) in super::super::history_compat::additional_callers(root, case)? {
            let path = root.join(name);
            check(&path)?;
            if originals.insert(path.clone(), fs::read(&path)?).is_some() {
                return fail("Historical caller bridge overlaps original source inventory");
            }
            replacements.insert(path, replacement.bytes);
            adaptations.push(replacement.receipt);
        }
        let mut guard = Self {
            originals,
            adaptations,
            restored: false,
        };
        for (path, bytes) in replacements {
            if let Err(error) = fs::write(path, bytes) {
                guard.restore()?;
                return Err(error.into());
            }
        }
        guard.publish_adaptations(root, case)?;
        Ok(guard)
    }
    pub(super) fn publish_adaptations(&self, root: &Path, case: &Case) -> Result<()> {
        if self.adaptations.is_empty() {
            return Ok(());
        }
        let directory = root.join("build/history");
        fs::create_dir_all(&directory)?;
        let path = directory.join(format!(
            "adaptation-{}.json",
            // Several original proofs intentionally run the same named test
            // against two distinct historical snapshots. Keep both receipts.
            super::super::sha(format!("{}:{}:{}", case.commit, case.target, case.test).as_bytes())
        ));
        fs::write(&path, serde_json::to_vec_pretty(&self.adaptations)?)?;
        eprintln!(
            "Historical proof uses an explicitly labeled native semantic adaptation: {}",
            path.display()
        );
        Ok(())
    }
    pub fn restore(&mut self) -> Result<()> {
        if self.restored {
            return Ok(());
        }
        let mut failed = Vec::new();
        for (path, bytes) in &self.originals {
            let result = regular(path, false).and_then(|_| {
                fs::write(path, bytes)?;
                if fs::read(path)? != *bytes {
                    return fail("Restoration readback differs");
                }
                Ok(())
            });
            if result.is_err() {
                failed.push(
                    path.file_name()
                        .and_then(|name| name.to_str())
                        .unwrap_or("source")
                        .to_owned(),
                );
            }
        }
        if !failed.is_empty() {
            return fail(format!(
                "Fixed native source restoration failed: {}",
                failed.join(", ")
            ));
        }
        self.restored = true;
        Ok(())
    }
}
impl Drop for SourceSwap {
    fn drop(&mut self) {
        if !self.restored && self.restore().is_err() {
            eprintln!(
                "Fixed native source restoration remains incomplete; further proof is blocked"
            );
        }
    }
}
pub fn swapped<T>(
    root: &Path,
    case: &Case,
    inputs: &mut BTreeMap<(String, String, String), Vec<u8>>,
    operation: impl FnOnce() -> Result<T>,
) -> Result<T> {
    let mut guard = SourceSwap::prepare(root, case, inputs)?;
    let result = operation();
    guard.restore()?;
    result
}
