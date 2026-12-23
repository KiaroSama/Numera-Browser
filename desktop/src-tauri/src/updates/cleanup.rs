use super::{files, manifest, transaction::Journal};
use std::{fs, io, path::Path};

const PROTECTED_ROOT_NAMES: &[&str] = &[
    "data",
    "logs",
    "profiles",
    "trash",
    "secrets",
    "secrets.md",
    "vault",
    "settings",
    "extensions",
];

pub(super) fn prune(root: &Path, data_root: &Path) -> io::Result<u64> {
    if files::linked(&fs::symlink_metadata(root)?) {
        return Err(manifest::error("Cannot clean a linked installation"));
    }
    let root = root.canonicalize()?;
    let data_root = data_root.canonicalize()?;
    let mut directories = fs::read_dir(&root)?.collect::<Result<Vec<_>, _>>()?;
    directories.sort_by_key(fs::DirEntry::file_name);
    let mut plan = Vec::new();
    let mut bytes = 0u64;
    for entry in directories {
        let name = entry.file_name();
        let Some(identity) = name
            .to_str()
            .and_then(|name| name.strip_prefix(".numera-update-"))
        else {
            continue;
        };
        if manifest::decode_hex::<32>(identity).is_err() {
            continue;
        }
        let directory = entry.path();
        if data_root.starts_with(&directory) || directory.starts_with(&data_root) {
            return Err(manifest::error(
                "Update cache overlaps the active data root",
            ));
        }
        if !entry.file_type()?.is_dir() || files::linked(&fs::symlink_metadata(&directory)?) {
            return Err(manifest::error(
                "Update cache directory is not safe to clean",
            ));
        }
        let journal = Journal::load(&directory.join("journal.json"))?;
        if journal.root != root
            || !matches!(
                journal.phase.as_str(),
                "complete" | "cancelled" | "rolled-back" | "staging"
            )
        {
            continue;
        }
        if !journal.data_root.as_os_str().is_empty() {
            match journal.data_root.canonicalize() {
                Ok(recorded)
                    if recorded.starts_with(&directory) || directory.starts_with(&recorded) =>
                {
                    return Err(manifest::error(
                        "Update cache overlaps a recorded data root",
                    ));
                }
                Ok(_) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
        }
        let finalized = matches!(
            journal.phase.as_str(),
            "complete" | "cancelled" | "rolled-back"
        );
        let stale_names: &[&str] = if finalized {
            &[
                "archive.part",
                "failed",
                "next",
                "previous",
                "old-BUILD.json",
                "old-BUILD.sig",
            ]
        } else {
            &["archive.part", "failed", "next", "previous"]
        };
        for name in stale_names {
            let path = directory.join(name);
            match fs::symlink_metadata(&path) {
                Ok(meta) => {
                    bytes = bytes
                        .checked_add(size(&path, &meta)?)
                        .ok_or_else(|| manifest::error("Update cache size overflow"))?;
                    plan.push((path, meta.is_dir()));
                }
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => return Err(error),
            }
        }
    }
    for (path, directory) in plan {
        if directory {
            fs::remove_dir_all(path)?;
        } else {
            fs::remove_file(path)?;
        }
    }
    let scrapling_bytes = prune_scrapling_generations(&data_root)?;
    bytes
        .checked_add(scrapling_bytes)
        .ok_or_else(|| manifest::error("Update cache size overflow"))
}

/// Remove unreferenced `scrapling/generations/<id>` directories under `data_root`.
/// Fails closed (removes nothing) when the manifest is missing or malformed, and
/// never touches `data/`, `logs/`, `profiles/`, `trash/`, `secrets`, or linked paths.
fn prune_scrapling_generations(data_root: &Path) -> io::Result<u64> {
    let scrapling_dir = data_root.join("scrapling");
    let Ok(scrapling_meta) = fs::symlink_metadata(&scrapling_dir) else {
        return Ok(0);
    };
    if !scrapling_meta.is_dir() || files::linked(&scrapling_meta) {
        return Ok(0);
    }
    let gens_dir = scrapling_dir.join("generations");
    let Ok(gens_meta) = fs::symlink_metadata(&gens_dir) else {
        return Ok(0);
    };
    if !gens_meta.is_dir() || files::linked(&gens_meta) {
        return Ok(0);
    }
    let manifest_path = scrapling_dir.join("manifest.json");
    let Ok(manifest_bytes) = files::read(&manifest_path, manifest::METADATA_LIMIT) else {
        return Ok(0);
    };
    let Ok(manifest_value) = serde_json::from_slice::<serde_json::Value>(&manifest_bytes) else {
        return Ok(0);
    };
    let Some(object) = manifest_value.as_object() else {
        return Ok(0);
    };
    let active = object
        .get("active_generation")
        .and_then(serde_json::Value::as_str);
    let previous = object
        .get("previous_generation")
        .and_then(serde_json::Value::as_str);
    let gens_canon = gens_dir.canonicalize()?;
    if !gens_canon.starts_with(data_root) {
        return Err(manifest::error(
            "Scrapling generations path escapes the data root",
        ));
    }
    let mut plan = Vec::new();
    let mut bytes = 0u64;
    let mut entries = fs::read_dir(&gens_dir)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let name = entry.file_name();
        let Some(gen_id) = name.to_str() else {
            continue;
        };
        if matches!(gen_id, "." | "..")
            || PROTECTED_ROOT_NAMES
                .iter()
                .any(|protected| gen_id.eq_ignore_ascii_case(protected))
            || active == Some(gen_id)
            || previous == Some(gen_id)
        {
            continue;
        }
        let path = entry.path();
        let meta = fs::symlink_metadata(&path)?;
        if files::linked(&meta) || !meta.is_dir() {
            continue;
        }
        let entry_canon = path.canonicalize()?;
        if !entry_canon.starts_with(&gens_canon) {
            return Err(manifest::error(
                "Scrapling generation entry escapes its directory",
            ));
        }
        bytes = bytes
            .checked_add(size(&path, &meta)?)
            .ok_or_else(|| manifest::error("Scrapling cache size overflow"))?;
        plan.push(path);
    }
    for path in plan {
        fs::remove_dir_all(path)?;
    }
    Ok(bytes)
}

fn size(path: &Path, meta: &fs::Metadata) -> io::Result<u64> {
    if files::linked(meta) {
        if meta.is_symlink() {
            return Ok(0);
        }
        return Err(manifest::error("Update cache contains a reparse point"));
    }
    if meta.is_file() {
        return Ok(meta.len());
    }
    if !meta.is_dir() {
        return Err(manifest::error(
            "Update cache contains an unexpected file type",
        ));
    }
    let mut bytes = 0u64;
    for entry in fs::read_dir(path)? {
        let path = entry?.path();
        bytes = bytes
            .checked_add(size(&path, &fs::symlink_metadata(&path)?)?)
            .ok_or_else(|| manifest::error("Update cache size overflow"))?;
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::super::transaction;
    use super::*;

    struct Scratch(std::path::PathBuf);
    impl Scratch {
        fn new(label: &str) -> Self {
            let path = std::env::temp_dir().join(format!(
                "numera-cleanup-{label}-{}-{}",
                std::process::id(),
                files::nonce()
                    .expect("nonce")
                    .chars()
                    .take(12)
                    .collect::<String>()
            ));
            fs::create_dir_all(&path).expect("create temp");
            Self(path)
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn prune_removes_old_build_and_unreferenced_generations_while_preserving_protected_data(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let fixture = Scratch::new("guard");
        let root = &fixture.0;
        let data = root.join("data");
        let protected = [
            (
                data.join("profiles/p1/state.json"),
                b"profile-bytes".as_slice(),
            ),
            (data.join("logs/runtime.log"), b"log-bytes".as_slice()),
            (data.join("trash/item.bin"), b"trash-bytes".as_slice()),
            (data.join("secrets/key.bin"), b"secret-bytes".as_slice()),
            (root.join("logs/app.log"), b"root-log-bytes".as_slice()),
            (
                root.join("profiles/root.json"),
                b"root-profile-bytes".as_slice(),
            ),
            (root.join("trash/old.bin"), b"root-trash-bytes".as_slice()),
            (root.join("secrets.md"), b"root-secret-bytes".as_slice()),
        ];
        for (path, bytes) in &protected {
            if let Some(parent) = path.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(path, bytes)?;
        }

        // Valid scrapling manifest referencing active + previous generations.
        let scrapling = data.join("scrapling");
        let gens = scrapling.join("generations");
        for (gen_id, payload) in [
            ("gen-active", b"active".as_slice()),
            ("gen-prev", b"prev".as_slice()),
            ("gen-stale", b"stale123".as_slice()),
        ] {
            let dir = gens.join(gen_id);
            fs::create_dir_all(&dir)?;
            fs::write(dir.join("bundle.bin"), payload)?;
        }
        fs::write(
            scrapling.join("manifest.json"),
            br#"{"active_generation":"gen-active","previous_generation":"gen-prev"}"#,
        )?;

        // Finalized journal: old-BUILD.* and backup/archive.part must be pruned.
        let mut done = transaction::create(root, &"a".repeat(64))?;
        assert!(done.clean_old, "clean_old must default to true");
        done.data_root = data.clone();
        done.phase = "complete".into();
        done.save()?;
        fs::create_dir(done.backup())?;
        fs::write(done.backup().join("numera"), b"old")?; // 3
        fs::write(done.directory.join("archive.part"), b"cache")?; // 5
        files::write(&done.directory.join("old-BUILD.json"), b"meta")?; // 4
        files::write(&done.directory.join("old-BUILD.sig"), b"sig")?; // 3

        // Active staging journal: old-BUILD.* must be retained while staging.
        let mut staging = transaction::create(root, &"b".repeat(64))?;
        staging.data_root = data.clone();
        staging.phase = "staging".into();
        staging.save()?;
        files::write(&staging.directory.join("old-BUILD.json"), b"keep-meta")?;
        files::write(&staging.directory.join("old-BUILD.sig"), b"keep-sig")?;

        let removed = prune(root, &data)?;
        assert_eq!(removed, 3 + 5 + 4 + 3 + 8); // backup + archive.part + old-BUILD.* + gen-stale
        assert_eq!(prune(root, &data)?, 0);

        assert!(!done.directory.join("old-BUILD.json").exists());
        assert!(!done.directory.join("old-BUILD.sig").exists());
        assert!(staging.directory.join("old-BUILD.json").is_file());
        assert!(staging.directory.join("old-BUILD.sig").is_file());
        assert!(!gens.join("gen-stale").exists());
        assert_eq!(fs::read(gens.join("gen-active/bundle.bin"))?, b"active");
        assert_eq!(fs::read(gens.join("gen-prev/bundle.bin"))?, b"prev");

        for (path, expected) in &protected {
            assert_eq!(
                fs::read(path)?,
                *expected,
                "protected path altered: {}",
                path.display()
            );
        }
        Ok(())
    }

    #[test]
    fn prune_retains_scrapling_generations_when_manifest_is_missing_or_invalid(
    ) -> Result<(), Box<dyn std::error::Error>> {
        let fixture = Scratch::new("fail-closed");
        let root = &fixture.0;
        let data = root.join("data");
        let gens = data.join("scrapling/generations/gen-unknown");
        fs::create_dir_all(&gens)?;
        fs::write(gens.join("bundle.bin"), b"keep-me")?;
        assert_eq!(prune(root, &data)?, 0);
        assert_eq!(fs::read(gens.join("bundle.bin"))?, b"keep-me");
        fs::write(data.join("scrapling/manifest.json"), b"{invalid-json")?;
        assert_eq!(prune(root, &data)?, 0);
        assert_eq!(fs::read(gens.join("bundle.bin"))?, b"keep-me");
        Ok(())
    }
}
