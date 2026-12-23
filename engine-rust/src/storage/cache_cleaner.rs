//! Safe inspector and cleaner for disposable Numera Browser caches and stale staging files.
//! Never touches profiles, dashboard twins, proxies, vault secrets, trash, tokens, config, or logs beyond retention.
use serde::{Deserialize, Serialize};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

const KEEP_LOGS_PER_FAMILY: usize = 5;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheCategory {
    pub id: String,
    pub label: String,
    pub bytes: u64,
    pub item_count: usize,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheInventory {
    pub total_reclaimable_bytes: u64,
    pub formatted_size: String,
    pub categories: Vec<CacheCategory>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheCleanResult {
    pub freed_bytes: u64,
    pub formatted_freed: String,
    pub removed_items: usize,
    pub remaining_bytes: u64,
    pub skipped_active: usize,
}

struct PlanEntry {
    path: PathBuf,
    is_dir: bool,
    bytes: u64,
    category: &'static str,
}

pub fn format_bytes(bytes: u64) -> String {
    const KIB: f64 = 1024.0;
    const MIB: f64 = KIB * 1024.0;
    const GIB: f64 = MIB * 1024.0;
    let b = bytes as f64;
    if bytes >= 1024 * 1024 * 1024 {
        format!("{:.2} GB", b / GIB)
    } else if bytes >= 1024 * 1024 {
        format!("{:.1} MB", b / MIB)
    } else if bytes >= 1024 {
        format!("{:.1} KB", b / KIB)
    } else {
        format!("{bytes} B")
    }
}

fn is_link_or_reparse(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        meta.file_type().is_symlink()
            || (meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0)
    }
    #[cfg(not(windows))]
    {
        meta.file_type().is_symlink()
    }
}

fn measure_entry(path: &Path) -> u64 {
    let Ok(meta) = fs::symlink_metadata(path) else {
        return 0;
    };
    if is_link_or_reparse(&meta) {
        return 0;
    }
    if meta.is_file() {
        return meta.len();
    }
    if !meta.is_dir() {
        return 0;
    }
    let mut total = 0u64;
    let Ok(rd) = fs::read_dir(path) else {
        return 0;
    };
    for entry in rd.flatten() {
        total = total.saturating_add(measure_entry(&entry.path()));
    }
    total
}

fn overlaps(a: &Path, b: &Path) -> bool {
    a.starts_with(b) || b.starts_with(a)
}

fn collect_update_staging(
    install_root: &Path,
    data_root: &Path,
    out: &mut Vec<PlanEntry>,
    skipped: &mut usize,
) {
    let Ok(rd) = fs::read_dir(install_root) else {
        return;
    };
    for entry in rd.flatten() {
        let name = entry.file_name();
        let Some(name_str) = name.to_str() else {
            continue;
        };
        if !name_str.starts_with(".numera-update-") {
            continue;
        }
        let dir = entry.path();
        if overlaps(&dir, data_root) {
            *skipped += 1;
            continue;
        }
        let Ok(meta) = fs::symlink_metadata(&dir) else {
            continue;
        };
        if !meta.is_dir() || is_link_or_reparse(&meta) {
            *skipped += 1;
            continue;
        }
        // Only clean disposable child artifacts inside completed/stale update dirs; never remove journal if active.
        let journal = dir.join("journal.json");
        if let Ok(raw) = fs::read_to_string(&journal)
            && let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw)
            && let Some(phase) = val.get("phase").and_then(serde_json::Value::as_str)
            && !matches!(phase, "complete" | "cancelled" | "rolled-back" | "staging")
        {
            *skipped += 1;
            continue;
        }
        for child in ["archive.part", "failed", "next", "previous"] {
            let path = dir.join(child);
            if let Ok(cm) = fs::symlink_metadata(&path)
                && !is_link_or_reparse(&cm)
            {
                let bytes = measure_entry(&path);
                out.push(PlanEntry {
                    path,
                    is_dir: cm.is_dir(),
                    bytes,
                    category: "update_staging",
                });
            }
        }
    }
}

fn collect_scrapling_stale(data_root: &Path, out: &mut Vec<PlanEntry>, skipped: &mut usize) {
    let scrapling_dir = data_root.join("scrapling");
    let gens_dir = scrapling_dir.join("generations");
    if !gens_dir.is_dir() {
        return;
    }
    let manifest_path = scrapling_dir.join("manifest.json");
    let active = fs::read_to_string(&manifest_path)
        .ok()
        .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
        .map(|v| {
            let a = v
                .get("active_generation")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned);
            let p = v
                .get("previous_generation")
                .and_then(serde_json::Value::as_str)
                .map(str::to_owned);
            (a, p)
        })
        .unwrap_or((None, None));
    let Ok(rd) = fs::read_dir(&gens_dir) else {
        return;
    };
    for entry in rd.flatten() {
        let name = entry.file_name();
        let Some(gen_id) = name.to_str() else {
            continue;
        };
        if active.0.as_deref() == Some(gen_id) || active.1.as_deref() == Some(gen_id) {
            *skipped += 1;
            continue;
        }
        let path = entry.path();
        if let Ok(meta) = fs::symlink_metadata(&path)
            && !is_link_or_reparse(&meta)
            && meta.is_dir()
        {
            out.push(PlanEntry {
                bytes: measure_entry(&path),
                path,
                is_dir: true,
                category: "scrapling_old_generations",
            });
        }
    }
}

fn collect_staging_tmp(data_root: &Path, out: &mut Vec<PlanEntry>) {
    for rel in [".staging", "tmp", "cache"] {
        let dir = data_root.join(rel);
        let Ok(meta) = fs::symlink_metadata(&dir) else {
            continue;
        };
        if !meta.is_dir() || is_link_or_reparse(&meta) {
            continue;
        }
        let Ok(rd) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in rd.flatten() {
            let path = entry.path();
            if let Ok(em) = fs::symlink_metadata(&path)
                && !is_link_or_reparse(&em)
            {
                out.push(PlanEntry {
                    bytes: measure_entry(&path),
                    path,
                    is_dir: em.is_dir(),
                    category: "temp_staging",
                });
            }
        }
    }
}

fn log_family(name: &str) -> &str {
    name.split('_').next().unwrap_or(name)
}

fn collect_old_logs(logs_dir: &Path, out: &mut Vec<PlanEntry>) {
    let Ok(meta) = fs::symlink_metadata(logs_dir) else {
        return;
    };
    if !meta.is_dir() || is_link_or_reparse(&meta) {
        return;
    }
    let mut by_family: std::collections::BTreeMap<
        String,
        Vec<(std::time::SystemTime, PathBuf, u64)>,
    > = std::collections::BTreeMap::new();
    let Ok(rd) = fs::read_dir(logs_dir) else {
        return;
    };
    for entry in rd.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("log") {
            continue;
        }
        let Ok(fm) = fs::symlink_metadata(&path) else {
            continue;
        };
        if !fm.is_file() || is_link_or_reparse(&fm) {
            continue;
        }
        let name = entry.file_name();
        let family = log_family(&name.to_string_lossy()).to_owned();
        let mtime = fm.modified().unwrap_or(std::time::UNIX_EPOCH);
        by_family
            .entry(family)
            .or_default()
            .push((mtime, path, fm.len()));
    }
    for mut files in by_family.into_values() {
        files.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| b.1.cmp(&a.1)));
        for (_, path, bytes) in files.into_iter().skip(KEEP_LOGS_PER_FAMILY) {
            out.push(PlanEntry {
                path,
                is_dir: false,
                bytes,
                category: "old_logs",
            });
        }
    }
}

fn build_plan(install_root: &Path, data_root: &Path) -> (Vec<PlanEntry>, usize) {
    let mut entries = Vec::new();
    let mut skipped = 0usize;
    let canon_install = install_root
        .canonicalize()
        .unwrap_or_else(|_| install_root.to_path_buf());
    let canon_data = data_root
        .canonicalize()
        .unwrap_or_else(|_| data_root.to_path_buf());
    collect_update_staging(&canon_install, &canon_data, &mut entries, &mut skipped);
    collect_scrapling_stale(&canon_data, &mut entries, &mut skipped);
    collect_staging_tmp(&canon_data, &mut entries);
    collect_old_logs(&canon_data.join("logs"), &mut entries);
    if canon_install != canon_data {
        collect_old_logs(&canon_install.join("logs"), &mut entries);
    }
    (entries, skipped)
}

fn summarize(entries: &[PlanEntry]) -> CacheInventory {
    let defs = [
        ("update_staging", "Previous versions & update staging"),
        ("scrapling_old_generations", "Unused parser generations"),
        ("temp_staging", "Temporary staging & cache files"),
        ("old_logs", "Old rotated log files"),
    ];
    let mut categories = Vec::with_capacity(defs.len());
    let mut total = 0u64;
    for (id, label) in defs {
        let mut bytes = 0u64;
        let mut count = 0usize;
        for entry in entries {
            if entry.category == id {
                bytes = bytes.saturating_add(entry.bytes);
                count += 1;
            }
        }
        total = total.saturating_add(bytes);
        categories.push(CacheCategory {
            id: id.to_owned(),
            label: label.to_owned(),
            bytes,
            item_count: count,
        });
    }
    CacheInventory {
        total_reclaimable_bytes: total,
        formatted_size: format_bytes(total),
        categories,
    }
}

pub fn inspect_caches(install_root: &Path, data_root: &Path) -> CacheInventory {
    let (entries, _) = build_plan(install_root, data_root);
    summarize(&entries)
}

pub fn clean_caches(install_root: &Path, data_root: &Path) -> io::Result<CacheCleanResult> {
    let (entries, mut skipped_active) = build_plan(install_root, data_root);
    let mut freed = 0u64;
    let mut removed = 0usize;
    for entry in entries {
        let Ok(meta) = fs::symlink_metadata(&entry.path) else {
            continue;
        };
        if is_link_or_reparse(&meta) {
            skipped_active += 1;
            continue;
        }
        let outcome = if entry.is_dir {
            fs::remove_dir_all(&entry.path)
        } else {
            fs::remove_file(&entry.path)
        };
        match outcome {
            Ok(()) => {
                freed = freed.saturating_add(entry.bytes);
                removed += 1;
            }
            Err(_) => {
                skipped_active += 1;
            }
        }
    }
    let remaining = inspect_caches(install_root, data_root).total_reclaimable_bytes;
    Ok(CacheCleanResult {
        freed_bytes: freed,
        formatted_freed: format_bytes(freed),
        removed_items: removed,
        remaining_bytes: remaining,
        skipped_active,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn tmp_dir(label: &str) -> PathBuf {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::env::temp_dir().join(format!("numera-cache-test-{label}-{stamp}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).ok();
        dir
    }

    #[test]
    fn format_bytes_human_units() {
        assert_eq!(format_bytes(0), "0 B");
        assert_eq!(format_bytes(2048), "2.0 KB");
        assert_eq!(format_bytes(5 * 1024 * 1024), "5.0 MB");
        assert_eq!(format_bytes(2 * 1024 * 1024 * 1024), "2.00 GB");
    }

    #[test]
    fn inspect_and_clean_preserves_protected_data_and_active_generations() {
        let root = tmp_dir("clean");
        let data = root.join("data");
        fs::create_dir_all(data.join("profiles")).ok();
        fs::write(data.join("profiles/keep.json"), b"secret-profile").ok();
        fs::create_dir_all(data.join("tmp")).ok();
        fs::write(data.join("tmp/scratch.bin"), vec![1u8; 4096]).ok();
        let upd = root.join(".numera-update-deadbeef");
        fs::create_dir_all(upd.join("previous")).ok();
        fs::write(upd.join("journal.json"), r#"{"phase":"complete"}"#).ok();
        fs::write(upd.join("previous/old.bin"), vec![2u8; 8192]).ok();
        let gens = data.join("scrapling/generations");
        fs::create_dir_all(gens.join("active-1")).ok();
        fs::create_dir_all(gens.join("stale-0")).ok();
        fs::write(gens.join("active-1/keep"), b"ok").ok();
        fs::write(gens.join("stale-0/old"), vec![3u8; 2048]).ok();
        fs::write(
            data.join("scrapling/manifest.json"),
            r#"{"active_generation":"active-1"}"#,
        )
        .ok();

        let before = inspect_caches(&root, &data);
        assert_eq!(before.total_reclaimable_bytes, 4096 + 8192 + 2048);

        let cleaned = clean_caches(&root, &data).ok();
        assert_eq!(cleaned.as_ref().map(|r| r.freed_bytes), Some(14336));
        assert_eq!(cleaned.as_ref().map(|r| r.remaining_bytes), Some(0));
        assert!(data.join("profiles/keep.json").is_file());
        assert!(gens.join("active-1/keep").is_file());
        assert!(!gens.join("stale-0").exists());
        assert!(!upd.join("previous").exists());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn old_logs_keeps_five_newest_per_family() {
        let root = tmp_dir("logs");
        let logs = root.join("logs");
        fs::create_dir_all(&logs).ok();
        for i in 0..8 {
            let p = logs.join(format!("desktop-updates_2026-12-0{i}.log"));
            fs::write(&p, vec![b'x'; 512]).ok();
        }
        let inv = inspect_caches(&root, &root);
        let log_cat = inv.categories.iter().find(|c| c.id == "old_logs");
        assert_eq!(log_cat.map(|c| c.item_count), Some(3));
        assert_eq!(log_cat.map(|c| c.bytes), Some(3 * 512));
        let _ = fs::remove_dir_all(&root);
    }
}
