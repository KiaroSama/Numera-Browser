//! Embedded GoLogin 4.61.0 catalogs (zero PII, zero extra crates, loaded once via `OnceLock`).
use serde_json::Value;
use std::collections::BTreeMap;
use std::sync::OnceLock;

#[derive(Debug, Clone)]
pub struct LanguageEntry {
    pub code: String,
    pub label: String,
}

#[derive(Debug, Clone)]
pub struct TimezoneEntry {
    pub id: String,
    pub offset: String,
}

#[derive(Debug, Clone)]
pub struct PresetsCatalog {
    pub browser_versions: Vec<String>,
    pub desktop_resolutions: Vec<String>,
    pub android_resolutions: Vec<String>,
    pub cpu_threads: Vec<u64>,
    pub ram_options: Vec<u64>,
    pub geo_accuracy_steps: Vec<u64>,
    pub start_url_modes: Vec<String>,
    pub default_bookmarks: Vec<String>,
    pub columns: Vec<String>,
}

static LANGUAGES: OnceLock<Vec<LanguageEntry>> = OnceLock::new();
static WEBGL: OnceLock<BTreeMap<String, Vec<String>>> = OnceLock::new();
static TIMEZONES: OnceLock<Vec<TimezoneEntry>> = OnceLock::new();
static FONTS: OnceLock<Vec<String>> = OnceLock::new();
static PRESETS: OnceLock<PresetsCatalog> = OnceLock::new();

fn str_vec(val: &Value) -> Vec<String> {
    val.as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn u64_vec(val: &Value) -> Vec<u64> {
    val.as_array()
        .map(|arr| arr.iter().filter_map(Value::as_u64).collect())
        .unwrap_or_default()
}

pub fn languages() -> &'static [LanguageEntry] {
    LANGUAGES.get_or_init(|| {
        let raw: Value =
            serde_json::from_str(include_str!("../data/languages.json")).unwrap_or(Value::Null);
        raw.as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|item| {
                        let code = item["code"].as_str()?.to_owned();
                        let label = item["label"].as_str().unwrap_or(&code).to_owned();
                        Some(LanguageEntry { code, label })
                    })
                    .collect()
            })
            .unwrap_or_default()
    })
}

pub fn webgl_map() -> &'static BTreeMap<String, Vec<String>> {
    WEBGL.get_or_init(|| {
        let raw: Value =
            serde_json::from_str(include_str!("../data/webgl.json")).unwrap_or(Value::Null);
        let mut map = BTreeMap::new();
        if let Some(obj) = raw.as_object() {
            for (k, v) in obj {
                map.insert(k.clone(), str_vec(v));
            }
        }
        map
    })
}

pub fn webgl_vendors() -> Vec<&'static str> {
    webgl_map().keys().map(String::as_str).collect()
}

pub fn webgl_renderers(vendor: &str) -> &'static [String] {
    if let Some(list) = webgl_map().get(vendor) {
        return list.as_slice();
    }
    let lower = vendor.trim().to_ascii_lowercase();
    for (k, v) in webgl_map() {
        if k.to_ascii_lowercase() == lower
            || (!lower.is_empty() && k.to_ascii_lowercase().contains(&lower))
        {
            return v.as_slice();
        }
    }
    &[]
}

pub fn first_renderer_for(vendor: &str) -> Option<&'static str> {
    webgl_renderers(vendor).first().map(String::as_str)
}

pub fn timezones() -> &'static [TimezoneEntry] {
    TIMEZONES.get_or_init(|| {
        let raw: Value =
            serde_json::from_str(include_str!("../data/timezones.json")).unwrap_or(Value::Null);
        raw.as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|item| {
                        let id = item["id"].as_str()?.to_owned();
                        let offset = item["offset"].as_str().unwrap_or("").to_owned();
                        Some(TimezoneEntry { id, offset })
                    })
                    .collect()
            })
            .unwrap_or_default()
    })
}

pub fn timezone_label(id: &str) -> String {
    if let Some(entry) = timezones().iter().find(|t| t.id == id) {
        if entry.offset.is_empty() {
            entry.id.clone()
        } else {
            format!("{} ({})", entry.id, entry.offset)
        }
    } else {
        id.to_owned()
    }
}

pub fn fonts() -> &'static [String] {
    FONTS.get_or_init(|| {
        let raw: Value =
            serde_json::from_str(include_str!("../data/fonts.json")).unwrap_or(Value::Null);
        str_vec(&raw)
    })
}

pub fn presets() -> &'static PresetsCatalog {
    PRESETS.get_or_init(|| {
        let raw: Value =
            serde_json::from_str(include_str!("../data/presets.json")).unwrap_or(Value::Null);
        let browser_versions = str_vec(&raw["browserVersions"]);
        let desktop_resolutions = str_vec(&raw["desktopResolutions"]);
        let android_resolutions = str_vec(&raw["androidResolutions"]);
        let cpu_threads = u64_vec(&raw["cpuThreads"]);
        let ram_options = u64_vec(&raw["ramOptions"]);
        let geo_accuracy_steps = u64_vec(&raw["geoAccuracySteps"]);
        let start_url_modes = str_vec(&raw["startUrlModes"]);
        PresetsCatalog {
            browser_versions: if browser_versions.is_empty() {
                vec!["158.0.0.0".into(), "159.0.0.0".into()]
            } else {
                browser_versions
            },
            desktop_resolutions: if desktop_resolutions.is_empty() {
                vec!["1920x1080".into(), "1440x900".into()]
            } else {
                desktop_resolutions
            },
            android_resolutions: if android_resolutions.is_empty() {
                vec!["393x851".into(), "412x915".into()]
            } else {
                android_resolutions
            },
            cpu_threads: if cpu_threads.is_empty() {
                vec![4, 8, 12, 16]
            } else {
                cpu_threads
            },
            ram_options: if ram_options.is_empty() {
                vec![4, 8, 16, 32]
            } else {
                ram_options
            },
            geo_accuracy_steps: if geo_accuracy_steps.is_empty() {
                vec![10, 20, 30, 50, 60, 70, 90, 100]
            } else {
                geo_accuracy_steps
            },
            start_url_modes: if start_url_modes.is_empty() {
                vec![
                    "Open new tab page".into(),
                    "Previously opened tabs".into(),
                    "Specified pages".into(),
                ]
            } else {
                start_url_modes
            },
            default_bookmarks: str_vec(&raw["defaultBookmarks"]),
            columns: str_vec(&raw["columns"]),
        }
    })
}

pub fn browser_version_options() -> Vec<(String, String)> {
    presets()
        .browser_versions
        .iter()
        .map(|v| {
            let major = v.split('.').next().unwrap_or(v);
            (v.clone(), format!("Chrome {major}"))
        })
        .collect()
}

pub fn format_accept_language(codes: &[String]) -> String {
    if codes.is_empty() {
        return "en-US,en;q=0.9".into();
    }
    let mut parts = Vec::with_capacity(codes.len());
    for (idx, code) in codes.iter().enumerate() {
        let trimmed = code.trim();
        if trimmed.is_empty() {
            continue;
        }
        if idx == 0 {
            parts.push(trimmed.to_owned());
        } else {
            let q = 10usize.saturating_sub(idx).max(1);
            parts.push(format!("{trimmed};q=0.{q}"));
        }
    }
    if parts.is_empty() {
        "en-US,en;q=0.9".into()
    } else {
        parts.join(",")
    }
}

pub fn search_languages(query: &str) -> Vec<&'static LanguageEntry> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return languages().iter().collect();
    }
    languages()
        .iter()
        .filter(|e| {
            e.code.to_ascii_lowercase().contains(&q) || e.label.to_ascii_lowercase().contains(&q)
        })
        .collect()
}

pub fn search_fonts(query: &str) -> Vec<&'static str> {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return fonts().iter().map(String::as_str).collect();
    }
    fonts()
        .iter()
        .filter(|f| f.to_ascii_lowercase().contains(&q))
        .map(String::as_str)
        .collect()
}

pub const PROCESSOR_GENS: [&str; 5] = ["M1", "M2", "M3", "M4", "M5"];

/// GoLogin 4-group Column Settings metadata: `(group_name, &[(column_id, label)])`.
/// Every ID listed here renders a real header and cell in `render_profiles.rs`.
pub const COLUMN_GROUPS: [(&str, &[(&str, &str)]); 4] = [
    (
        "Proxies",
        &[
            ("proxyType", "Proxy Type"),
            ("proxyPort", "Proxy Port"),
            ("proxyUser", "Proxy Username"),
        ],
    ),
    ("Profile Notes", &[("tags", "Tags"), ("folders", "Folders")]),
    (
        "Profile Info",
        &[
            ("os", "OS"),
            ("browserVersion", "Browser Version"),
            ("environment", "Environment"),
            ("engine", "Engine"),
            ("audit", "Audit"),
        ],
    ),
    (
        "Date & Time",
        &[
            ("lastActive", "Last Active"),
            ("lastUpdate", "Last Update"),
            ("created", "Created"),
        ],
    ),
];
