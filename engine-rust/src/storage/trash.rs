//! Recoverable local profile Trash store under `<data_dir>/trash/<profile_id>/`.
//!
//! Soft-deleting a profile moves `<data_dir>/profiles/<id>.json`,
//! `<data_dir>/dashboard/<id>.json`, and any `<id>.*` companion metadata files
//! without deleting vault secrets or recording secret values in `meta.json`.

use super::{atomic::write_json, paths::safe_id};
use crate::vault;
use chrono::{SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    error::Error,
    fmt, fs, io,
    path::{Path, PathBuf},
};

const TRASH_DIR: &str = "trash";
const PROFILES_DIR: &str = "profiles";
const DASHBOARD_DIR: &str = "dashboard";
const COMPANIONS_DIR: &str = "companions";
const META_FILE: &str = "meta.json";
const PROFILE_FILE: &str = "profile.json";
const DASHBOARD_FILE: &str = "dashboard.json";

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrashedProfileMeta {
    pub profile_id: String,
    pub name: String,
    pub deleted_at: String,
    pub has_vault_secret: bool,
}

#[derive(Debug)]
pub enum TrashError {
    InvalidId(String),
    NotFound(String),
    Conflict(String),
    CorruptMeta(String),
    Io(io::Error),
}

impl fmt::Display for TrashError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidId(msg) => f.write_str(msg),
            Self::NotFound(msg) => f.write_str(msg),
            Self::Conflict(msg) => f.write_str(msg),
            Self::CorruptMeta(msg) => f.write_str(msg),
            Self::Io(err) => write!(f, "{err}"),
        }
    }
}

impl Error for TrashError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Io(err) => Some(err),
            _ => None,
        }
    }
}

impl From<io::Error> for TrashError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

fn validate_id(profile_id: &str) -> Result<&str, TrashError> {
    if profile_id.contains('\0')
        || profile_id.contains('/')
        || profile_id.contains('\\')
        || profile_id.contains("..")
    {
        return Err(TrashError::InvalidId(
            "Profile ID contains disallowed path characters".into(),
        ));
    }
    safe_id(profile_id).map_err(|err| TrashError::InvalidId(err.to_string()))
}

fn is_link_or_reparse(path: &Path) -> Result<bool, TrashError> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            #[cfg(windows)]
            let reparse = {
                use std::os::windows::fs::MetadataExt;
                meta.file_attributes() & 0x400 != 0
            };
            #[cfg(not(windows))]
            let reparse = false;
            Ok(meta.file_type().is_symlink() || reparse)
        }
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(err) => Err(err.into()),
    }
}

fn ensure_not_linked(path: &Path) -> Result<(), TrashError> {
    if is_link_or_reparse(path)? {
        return Err(TrashError::InvalidId(format!(
            "Refusing to operate on symlinked path {}",
            path.display()
        )));
    }
    Ok(())
}

fn value_has_secret(value: &Value) -> bool {
    match value {
        Value::String(text) => vault::is_envelope(text),
        Value::Array(items) => items.iter().any(value_has_secret),
        Value::Object(map) => map.iter().any(|(key, val)| {
            let lower = key.to_ascii_lowercase();
            let is_secret_key = matches!(lower.as_str(), "password" | "pass");
            (is_secret_key && val.as_str().is_some_and(|s| !s.is_empty())) || value_has_secret(val)
        }),
        _ => false,
    }
}

fn read_json_optional(path: &Path) -> Result<Option<Value>, TrashError> {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err.into()),
    };
    Ok(serde_json::from_slice(&bytes).ok())
}

fn move_file_atomic(src: &Path, dst: &Path) -> io::Result<()> {
    if let Some(parent) = dst.parent() {
        fs::create_dir_all(parent)?;
    }
    match fs::rename(src, dst) {
        Ok(()) => Ok(()),
        Err(_) if src.exists() => {
            fs::copy(src, dst)?;
            let file = fs::File::open(dst)?;
            file.sync_all()?;
            drop(file);
            fs::remove_file(src)?;
            Ok(())
        }
        Err(err) => Err(err),
    }
}

fn rollback_moves(moves: Vec<(PathBuf, PathBuf)>) {
    for (src, dst) in moves.into_iter().rev() {
        if dst.exists() && !src.exists() {
            let _ = move_file_atomic(&dst, &src);
        }
    }
}

fn companion_files(dir: &Path, id: &str) -> Result<Vec<(String, PathBuf)>, TrashError> {
    let prefix = format!("{id}.");
    let main_name = format!("{id}.json");
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(err.into()),
    };
    let mut found = Vec::new();
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !name.starts_with(&prefix) || name == main_name {
            continue;
        }
        if name.contains(".tmp-") || name.ends_with(".lock") {
            continue;
        }
        if is_link_or_reparse(&path)? {
            return Err(TrashError::InvalidId(format!(
                "Refusing to move symlinked companion {}",
                path.display()
            )));
        }
        if entry.file_type()?.is_file() {
            found.push((name.to_owned(), path));
        }
    }
    found.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(found)
}

fn trash_root(data_dir: &Path) -> PathBuf {
    data_dir.join(TRASH_DIR)
}

fn entry_dir(data_dir: &Path, id: &str) -> PathBuf {
    trash_root(data_dir).join(id)
}

/// Move a profile's JSON record, dashboard record, and dot-companions into Trash.
pub fn move_to_trash(data_dir: &Path, profile_id: &str) -> Result<TrashedProfileMeta, TrashError> {
    let id = validate_id(profile_id)?;
    let trash_base = trash_root(data_dir);
    let dest_dir = entry_dir(data_dir, id);
    ensure_not_linked(&trash_base)?;
    ensure_not_linked(&dest_dir)?;

    if dest_dir.exists() {
        return Err(TrashError::Conflict(format!(
            "Profile '{id}' already has an entry in Trash"
        )));
    }

    let profile_src = data_dir.join(PROFILES_DIR).join(format!("{id}.json"));
    let dash_src = data_dir.join(DASHBOARD_DIR).join(format!("{id}.json"));
    ensure_not_linked(&profile_src)?;
    ensure_not_linked(&dash_src)?;

    let profile_companions = companion_files(&data_dir.join(PROFILES_DIR), id)?;
    let dash_companions = companion_files(&data_dir.join(DASHBOARD_DIR), id)?;

    let has_profile = profile_src.exists();
    let has_dash = dash_src.exists();
    if !has_profile && !has_dash && profile_companions.is_empty() && dash_companions.is_empty() {
        return Err(TrashError::NotFound(format!(
            "Profile '{id}' was not found in active storage"
        )));
    }

    let profile_json = if has_profile {
        read_json_optional(&profile_src)?
    } else {
        None
    };
    let dash_json = if has_dash {
        read_json_optional(&dash_src)?
    } else {
        None
    };

    let name = profile_json
        .as_ref()
        .and_then(|v| v.get("name"))
        .and_then(Value::as_str)
        .or_else(|| {
            dash_json
                .as_ref()
                .and_then(|v| v.get("name"))
                .and_then(Value::as_str)
        })
        .unwrap_or(id)
        .to_owned();

    let has_vault_secret = profile_json.as_ref().is_some_and(value_has_secret)
        || dash_json.as_ref().is_some_and(value_has_secret);

    let meta = TrashedProfileMeta {
        profile_id: id.to_owned(),
        name,
        deleted_at: Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true),
        has_vault_secret,
    };

    fs::create_dir_all(&dest_dir)?;
    let mut moved: Vec<(PathBuf, PathBuf)> = Vec::new();

    let result = (|| -> Result<(), TrashError> {
        if has_profile {
            let dst = dest_dir.join(PROFILE_FILE);
            move_file_atomic(&profile_src, &dst)?;
            moved.push((profile_src.clone(), dst));
        }
        if has_dash {
            let dst = dest_dir.join(DASHBOARD_FILE);
            move_file_atomic(&dash_src, &dst)?;
            moved.push((dash_src.clone(), dst));
        }
        for (file_name, src) in &profile_companions {
            let dst = dest_dir
                .join(COMPANIONS_DIR)
                .join(PROFILES_DIR)
                .join(file_name);
            move_file_atomic(src, &dst)?;
            moved.push((src.clone(), dst));
        }
        for (file_name, src) in &dash_companions {
            let dst = dest_dir
                .join(COMPANIONS_DIR)
                .join(DASHBOARD_DIR)
                .join(file_name);
            move_file_atomic(src, &dst)?;
            moved.push((src.clone(), dst));
        }
        let meta_val = serde_json::to_value(&meta).unwrap_or_else(|_| {
            json!({
                "profile_id": meta.profile_id,
                "name": meta.name,
                "deleted_at": meta.deleted_at,
                "has_vault_secret": meta.has_vault_secret
            })
        });
        write_json(&dest_dir.join(META_FILE), &meta_val)?;
        Ok(())
    })();

    if let Err(err) = result {
        rollback_moves(moved);
        let _ = fs::remove_dir_all(&dest_dir);
        return Err(err);
    }
    Ok(meta)
}

fn read_meta(dir: &Path, expected_id: &str) -> Result<TrashedProfileMeta, TrashError> {
    let meta_path = dir.join(META_FILE);
    ensure_not_linked(&meta_path)?;
    let bytes = fs::read(&meta_path).map_err(|err| {
        if err.kind() == io::ErrorKind::NotFound {
            TrashError::CorruptMeta(format!(
                "Missing meta.json for trashed profile '{expected_id}'"
            ))
        } else {
            TrashError::Io(err)
        }
    })?;
    let meta: TrashedProfileMeta = serde_json::from_slice(&bytes).map_err(|err| {
        TrashError::CorruptMeta(format!(
            "Invalid meta.json for trashed profile '{expected_id}': {err}"
        ))
    })?;
    if meta.profile_id != expected_id {
        return Err(TrashError::CorruptMeta(format!(
            "meta.json profile_id '{}' does not match folder '{expected_id}'",
            meta.profile_id
        )));
    }
    Ok(meta)
}

/// List all valid trashed profiles sorted newest-first, then by profile ID.
pub fn list_trashed(data_dir: &Path) -> Result<Vec<TrashedProfileMeta>, TrashError> {
    let base = trash_root(data_dir);
    ensure_not_linked(&base)?;
    let entries = match fs::read_dir(&base) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(err.into()),
    };
    let mut items = Vec::new();
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if is_link_or_reparse(&path)? || !entry.file_type()?.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if validate_id(name).is_err() {
            continue;
        }
        items.push(read_meta(&path, name)?);
    }
    items.sort_by(|a, b| {
        b.deleted_at
            .cmp(&a.deleted_at)
            .then_with(|| a.profile_id.cmp(&b.profile_id))
    });
    Ok(items)
}

fn collect_companion_restores(
    src_dir: &Path,
    dst_dir: &Path,
) -> Result<Vec<(PathBuf, PathBuf)>, TrashError> {
    let entries = match fs::read_dir(src_dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(err) => return Err(err.into()),
    };
    let mut plan = Vec::new();
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        ensure_not_linked(&path)?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        if let Some(name) = path.file_name() {
            let dst = dst_dir.join(name);
            plan.push((path, dst));
        }
    }
    Ok(plan)
}

/// Restore a profile from Trash back into active storage.
///
/// Refuses with `TrashError::Conflict` if any target file already exists.
pub fn restore_from_trash(
    data_dir: &Path,
    profile_id: &str,
) -> Result<TrashedProfileMeta, TrashError> {
    let id = validate_id(profile_id)?;
    let src_dir = entry_dir(data_dir, id);
    ensure_not_linked(&src_dir)?;
    if !src_dir.is_dir() {
        return Err(TrashError::NotFound(format!(
            "Profile '{id}' was not found in Trash"
        )));
    }
    let meta = read_meta(&src_dir, id)?;

    let mut plan: Vec<(PathBuf, PathBuf)> = Vec::new();
    let profile_src = src_dir.join(PROFILE_FILE);
    let profile_dst = data_dir.join(PROFILES_DIR).join(format!("{id}.json"));
    if profile_src.exists() {
        plan.push((profile_src, profile_dst));
    }
    let dash_src = src_dir.join(DASHBOARD_FILE);
    let dash_dst = data_dir.join(DASHBOARD_DIR).join(format!("{id}.json"));
    if dash_src.exists() {
        plan.push((dash_src, dash_dst));
    }
    plan.extend(collect_companion_restores(
        &src_dir.join(COMPANIONS_DIR).join(PROFILES_DIR),
        &data_dir.join(PROFILES_DIR),
    )?);
    plan.extend(collect_companion_restores(
        &src_dir.join(COMPANIONS_DIR).join(DASHBOARD_DIR),
        &data_dir.join(DASHBOARD_DIR),
    )?);

    for (_, dst) in &plan {
        ensure_not_linked(dst)?;
        if dst.exists() {
            return Err(TrashError::Conflict(format!(
                "Cannot restore '{id}': active file already exists at {}",
                dst.display()
            )));
        }
    }

    let mut moved: Vec<(PathBuf, PathBuf)> = Vec::new();
    let result = (|| -> Result<(), TrashError> {
        for (src, dst) in &plan {
            move_file_atomic(src, dst)?;
            moved.push((src.clone(), dst.clone()));
        }
        Ok(())
    })();
    if let Err(err) = result {
        rollback_moves(moved);
        return Err(err);
    }
    let _ = fs::remove_dir_all(&src_dir);
    Ok(meta)
}

/// Permanently remove a single profile from Trash. Returns `Ok(false)` if absent.
pub fn purge_trashed(data_dir: &Path, profile_id: &str) -> Result<bool, TrashError> {
    let id = validate_id(profile_id)?;
    let dir = entry_dir(data_dir, id);
    ensure_not_linked(&dir)?;
    if !dir.exists() {
        return Ok(false);
    }
    fs::remove_dir_all(&dir)?;
    Ok(true)
}

/// Permanently remove all valid trashed profiles and return the count removed.
pub fn empty_trash(data_dir: &Path) -> Result<usize, TrashError> {
    let base = trash_root(data_dir);
    ensure_not_linked(&base)?;
    let entries = match fs::read_dir(&base) {
        Ok(entries) => entries,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(0),
        Err(err) => return Err(err.into()),
    };
    let mut removed = 0usize;
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        if is_link_or_reparse(&path)? || !entry.file_type()?.is_dir() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if validate_id(name).is_err() {
            continue;
        }
        fs::remove_dir_all(&path)?;
        removed += 1;
    }
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    struct TempDir(PathBuf);
    impl TempDir {
        fn new(label: &str) -> io::Result<Self> {
            static COUNTER: AtomicU64 = AtomicU64::new(0);
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "numera-trash-test-{label}-{}-{n}",
                std::process::id()
            ));
            fs::create_dir_all(&path)?;
            Ok(Self(path))
        }
    }
    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn seed_profile(root: &Path, id: &str, name: &str, with_secret: bool) -> io::Result<()> {
        let profiles = root.join(PROFILES_DIR);
        let dashboard = root.join(DASHBOARD_DIR);
        fs::create_dir_all(&profiles)?;
        fs::create_dir_all(&dashboard)?;
        let secret = if with_secret {
            json!("super-secret-value")
        } else {
            Value::Null
        };
        let profile = json!({
            "id": id,
            "name": name,
            "proxy": { "host": "127.0.0.1", "port": 8080, "password": secret }
        });
        let dash = json!({ "id": id, "name": name });
        write_json(&profiles.join(format!("{id}.json")), &profile)?;
        write_json(&dashboard.join(format!("{id}.json")), &dash)?;
        fs::write(profiles.join(format!("{id}.identity.json")), b"{}")?;
        Ok(())
    }

    #[test]
    fn roundtrip_move_list_restore_preserves_files_and_hides_secrets() -> Result<(), Box<dyn Error>>
    {
        let dir = TempDir::new("roundtrip")?;
        seed_profile(&dir.0, "alpha_1", "Alpha", true)?;

        let meta = move_to_trash(&dir.0, "alpha_1")?;
        assert_eq!(meta.profile_id, "alpha_1");
        assert_eq!(meta.name, "Alpha");
        assert!(meta.has_vault_secret);
        assert!(!dir.0.join(PROFILES_DIR).join("alpha_1.json").exists());
        assert!(!dir.0.join(DASHBOARD_DIR).join("alpha_1.json").exists());

        let meta_raw = fs::read_to_string(dir.0.join(TRASH_DIR).join("alpha_1").join(META_FILE))?;
        assert!(!meta_raw.contains("super-secret-value"));

        let listed = list_trashed(&dir.0)?;
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].profile_id, "alpha_1");

        let restored = restore_from_trash(&dir.0, "alpha_1")?;
        assert_eq!(restored.profile_id, "alpha_1");
        assert!(dir.0.join(PROFILES_DIR).join("alpha_1.json").exists());
        assert!(dir.0.join(DASHBOARD_DIR).join("alpha_1.json").exists());
        assert!(
            dir.0
                .join(PROFILES_DIR)
                .join("alpha_1.identity.json")
                .exists()
        );
        assert!(list_trashed(&dir.0)?.is_empty());
        Ok(())
    }

    #[test]
    fn restore_refuses_active_id_conflict() -> Result<(), Box<dyn Error>> {
        let dir = TempDir::new("conflict")?;
        seed_profile(&dir.0, "dup-1", "Original", false)?;
        move_to_trash(&dir.0, "dup-1")?;
        seed_profile(&dir.0, "dup-1", "Replacement", false)?;

        let err = restore_from_trash(&dir.0, "dup-1");
        assert!(matches!(err, Err(TrashError::Conflict(_))));
        assert!(dir.0.join(TRASH_DIR).join("dup-1").join(META_FILE).exists());
        Ok(())
    }

    #[test]
    fn rejects_traversal_and_invalid_ids() -> Result<(), Box<dyn Error>> {
        let dir = TempDir::new("traversal")?;
        for bad in ["", "../evil", "a/b", "a\\b", "id\0bad", "CON", "a..b"] {
            assert!(matches!(
                move_to_trash(&dir.0, bad),
                Err(TrashError::InvalidId(_))
            ));
            assert!(matches!(
                restore_from_trash(&dir.0, bad),
                Err(TrashError::InvalidId(_))
            ));
            assert!(matches!(
                purge_trashed(&dir.0, bad),
                Err(TrashError::InvalidId(_))
            ));
        }
        Ok(())
    }

    #[test]
    fn purge_and_empty_trash_remove_entries() -> Result<(), Box<dyn Error>> {
        let dir = TempDir::new("purge-empty")?;
        seed_profile(&dir.0, "p1", "One", false)?;
        seed_profile(&dir.0, "p2", "Two", false)?;
        seed_profile(&dir.0, "p3", "Three", false)?;
        move_to_trash(&dir.0, "p1")?;
        move_to_trash(&dir.0, "p2")?;
        move_to_trash(&dir.0, "p3")?;

        assert!(purge_trashed(&dir.0, "p1")?);
        assert!(!purge_trashed(&dir.0, "p1")?);
        assert_eq!(list_trashed(&dir.0)?.len(), 2);

        let cleared = empty_trash(&dir.0)?;
        assert_eq!(cleared, 2);
        assert!(list_trashed(&dir.0)?.is_empty());
        assert_eq!(empty_trash(&dir.0)?, 0);
        Ok(())
    }
}
