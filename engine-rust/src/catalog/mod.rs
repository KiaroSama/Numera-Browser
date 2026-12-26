//! Embedded offline GoLogin-parity browser fingerprint and profile catalogs.
//!
//! Data files under `engine-rust/src/catalog/*.json` are split so every file
//! remains concise and maintainable (`<= 700` lines).

use serde::Serialize;
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashSet},
    error::Error,
    fmt,
    sync::OnceLock,
};

const WEBGL_NVIDIA_JSON: &str = include_str!("webgl_nvidia.json");
const WEBGL_AMD_JSON: &str = include_str!("webgl_amd.json");
const WEBGL_OTHER_JSON: &str = include_str!("webgl_other.json");
const TIMEZONES_JSON: &str = include_str!("timezones.json");
const LANGUAGES_JSON: &str = include_str!("languages.json");
const FONTS_JSON: &str = include_str!("fonts.json");
const COUNTRIES_JSON: &str = include_str!("countries.json");
const PRESETS_JSON: &str = include_str!("presets.json");

static FULL_CATALOG: OnceLock<FullCatalog> = OnceLock::new();

pub const SECTION_NAMES: &[&str] = &[
    "webgl",
    "webgl_vendors",
    "timezones",
    "languages",
    "fonts",
    "countries",
    "orbita_versions",
    "desktop_resolutions",
    "android_resolutions",
    "resolutions",
    "cpu_threads",
    "ram_options",
    "os_presets",
    "default_bookmarks",
    "geo_accuracy_steps",
    "columns",
    "start_url_modes",
    "proxy_types",
    "presets",
    "all",
];

#[derive(Debug)]
pub enum CatalogError {
    Json(serde_json::Error),
    UnknownSection(String),
    InitFailed,
}

impl fmt::Display for CatalogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Json(err) => write!(f, "Embedded catalog JSON error: {err}"),
            Self::UnknownSection(name) => write!(f, "Unknown catalog section '{name}'"),
            Self::InitFailed => f.write_str("Embedded catalog initialization failed"),
        }
    }
}

impl Error for CatalogError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Json(err) => Some(err),
            _ => None,
        }
    }
}

impl From<serde_json::Error> for CatalogError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct LanguageEntry {
    pub label: String,
    pub code: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct TimezoneEntry {
    pub label: String,
    pub iana: String,
    pub offset: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct OsPreset {
    pub id: String,
    pub label: String,
    pub family: String,
    pub nav_platform: String,
    pub ch_platform: String,
    pub mobile: bool,
    pub webgl_vendors: Vec<String>,
    pub resolution_pool: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, serde::Deserialize)]
pub struct PresetCatalog {
    pub orbita_versions: Vec<String>,
    pub desktop_resolutions: Vec<String>,
    pub android_resolutions: Vec<String>,
    pub cpu_threads: Vec<u16>,
    pub ram_options: Vec<u16>,
    pub os_presets: Vec<OsPreset>,
    pub default_bookmarks: Vec<String>,
    pub geo_accuracy_steps: Vec<u16>,
    pub columns: Vec<String>,
    pub start_url_modes: Vec<String>,
    pub proxy_types: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct CatalogCounts {
    pub webgl_vendors: usize,
    pub webgl_renderers: usize,
    pub timezones: usize,
    pub languages: usize,
    pub fonts: usize,
    pub countries: usize,
    pub orbita_versions: usize,
    pub desktop_resolutions: usize,
    pub android_resolutions: usize,
    pub cpu_threads: usize,
    pub ram_options: usize,
    pub os_presets: usize,
    pub default_bookmarks: usize,
    pub geo_accuracy_steps: usize,
    pub columns: usize,
    pub start_url_modes: usize,
    pub proxy_types: usize,
}

#[derive(Clone, Debug, Serialize)]
pub struct FullCatalog {
    pub webgl: BTreeMap<String, Vec<String>>,
    pub timezones: Vec<String>,
    pub timezone_entries: Vec<TimezoneEntry>,
    pub languages: Vec<String>,
    pub language_entries: Vec<LanguageEntry>,
    pub fonts: Vec<String>,
    pub countries: Vec<String>,
    pub presets: PresetCatalog,
}

impl FullCatalog {
    pub fn counts(&self) -> CatalogCounts {
        CatalogCounts {
            webgl_vendors: self.webgl.len(),
            webgl_renderers: self.webgl.values().map(Vec::len).sum(),
            timezones: self.timezones.len(),
            languages: self.languages.len(),
            fonts: self.fonts.len(),
            countries: self.countries.len(),
            orbita_versions: self.presets.orbita_versions.len(),
            desktop_resolutions: self.presets.desktop_resolutions.len(),
            android_resolutions: self.presets.android_resolutions.len(),
            cpu_threads: self.presets.cpu_threads.len(),
            ram_options: self.presets.ram_options.len(),
            os_presets: self.presets.os_presets.len(),
            default_bookmarks: self.presets.default_bookmarks.len(),
            geo_accuracy_steps: self.presets.geo_accuracy_steps.len(),
            columns: self.presets.columns.len(),
            start_url_modes: self.presets.start_url_modes.len(),
            proxy_types: self.presets.proxy_types.len(),
        }
    }
}

/// Extract trailing BCP-47 tag from a catalog label such as `"English (United States) (en-US)"`.
pub fn parse_language_code(label: &str) -> Option<&str> {
    let trimmed = label.trim();
    let open = trimmed.rfind('(')?;
    let rest = trimmed.get(open + 1..)?;
    let code = rest.strip_suffix(')')?;
    (!code.is_empty() && code.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'))
        .then_some(code)
}

/// Parse `"America/New_York (−05:00)"` into structured IANA name and ASCII-signed UTC offset.
pub fn parse_timezone(label: &str) -> TimezoneEntry {
    let trimmed = label.trim();
    if let Some((iana, rest)) = trimmed.rsplit_once(" (")
        && let Some(raw_offset) = rest.strip_suffix(')')
    {
        return TimezoneEntry {
            label: trimmed.to_owned(),
            iana: iana.to_owned(),
            offset: raw_offset.replace('\u{2212}', "-"),
        };
    }
    TimezoneEntry {
        label: trimmed.to_owned(),
        iana: trimmed.to_owned(),
        offset: String::new(),
    }
}

/// Format an HTTP `Accept-Language` header from ordered BCP-47 tags.
///
/// - Trims whitespace, skips empty tags, and deduplicates case-insensitively.
/// - For a single regional tag (e.g. `["en-US"]`), appends its base subtag (`en-US,en;q=0.9`).
/// - Assigns descending `q` weights from `0.9` down to a floor of `0.1`.
pub fn format_accept_language(codes: &[&str]) -> String {
    let mut ordered: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for raw in codes {
        let code = raw.trim();
        if code.is_empty() {
            continue;
        }
        let key = code.to_ascii_lowercase();
        if seen.insert(key) {
            ordered.push(code.to_owned());
        }
    }
    if ordered.len() == 1
        && let Some((base, _)) = ordered[0].split_once('-')
    {
        let base_key = base.to_ascii_lowercase();
        if !base.is_empty() && seen.insert(base_key) {
            ordered.push(base.to_owned());
        }
    }
    ordered
        .into_iter()
        .enumerate()
        .map(|(idx, code)| {
            if idx == 0 {
                code
            } else {
                let tenths = 10usize.saturating_sub(idx).max(1);
                format!("{code};q=0.{tenths}")
            }
        })
        .collect::<Vec<_>>()
        .join(",")
}

fn build_catalog() -> Result<FullCatalog, CatalogError> {
    let mut webgl: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for chunk in [WEBGL_NVIDIA_JSON, WEBGL_AMD_JSON, WEBGL_OTHER_JSON] {
        let parsed: BTreeMap<String, Vec<String>> = serde_json::from_str(chunk)?;
        for (vendor, renderers) in parsed {
            webgl.entry(vendor).or_default().extend(renderers);
        }
    }
    let timezones: Vec<String> = serde_json::from_str(TIMEZONES_JSON)?;
    let timezone_entries = timezones.iter().map(|tz| parse_timezone(tz)).collect();
    let languages: Vec<String> = serde_json::from_str(LANGUAGES_JSON)?;
    let language_entries = languages
        .iter()
        .map(|label| LanguageEntry {
            label: label.clone(),
            code: parse_language_code(label).unwrap_or(label).to_owned(),
        })
        .collect();
    let fonts: Vec<String> = serde_json::from_str(FONTS_JSON)?;
    let countries: Vec<String> = serde_json::from_str(COUNTRIES_JSON)?;
    let presets: PresetCatalog = serde_json::from_str(PRESETS_JSON)?;
    Ok(FullCatalog {
        webgl,
        timezones,
        timezone_entries,
        languages,
        language_entries,
        fonts,
        countries,
        presets,
    })
}

pub fn full_catalog() -> Result<&'static FullCatalog, CatalogError> {
    if let Some(catalog) = FULL_CATALOG.get() {
        return Ok(catalog);
    }
    let built = build_catalog()?;
    let _ = FULL_CATALOG.set(built);
    FULL_CATALOG.get().ok_or(CatalogError::InitFailed)
}

pub fn counts() -> Result<CatalogCounts, CatalogError> {
    Ok(full_catalog()?.counts())
}

pub fn webgl_renderers_for(vendor: &str) -> Result<Option<&'static [String]>, CatalogError> {
    Ok(full_catalog()?.webgl.get(vendor).map(Vec::as_slice))
}

pub fn summary() -> Result<Value, CatalogError> {
    let catalog = full_catalog()?;
    Ok(json!({
        "counts": catalog.counts(),
        "sections": SECTION_NAMES,
    }))
}

pub fn section(name: &str) -> Result<Value, CatalogError> {
    let catalog = full_catalog()?;
    let normalized = name.trim().to_ascii_lowercase().replace('-', "_");
    let value = match normalized.as_str() {
        "" | "summary" => return summary(),
        "all" => serde_json::to_value(catalog)?,
        "webgl" => json!({
            "vendor_count": catalog.webgl.len(),
            "renderer_count": catalog.webgl.values().map(Vec::len).sum::<usize>(),
            "vendors": catalog.webgl,
        }),
        "webgl_vendors" => {
            let vendors: Vec<&String> = catalog.webgl.keys().collect();
            json!({
                "count": vendors.len(),
                "items": vendors,
            })
        }
        "timezones" => json!({
            "count": catalog.timezones.len(),
            "items": catalog.timezones,
            "entries": catalog.timezone_entries,
        }),
        "languages" => json!({
            "count": catalog.languages.len(),
            "items": catalog.languages,
            "entries": catalog.language_entries,
        }),
        "fonts" => json!({
            "count": catalog.fonts.len(),
            "items": catalog.fonts,
        }),
        "countries" => json!({
            "count": catalog.countries.len(),
            "items": catalog.countries,
        }),
        "orbita_versions" | "chrome_versions" => json!({
            "count": catalog.presets.orbita_versions.len(),
            "items": catalog.presets.orbita_versions,
        }),
        "desktop_resolutions" => json!({
            "count": catalog.presets.desktop_resolutions.len(),
            "items": catalog.presets.desktop_resolutions,
        }),
        "android_resolutions" => json!({
            "count": catalog.presets.android_resolutions.len(),
            "items": catalog.presets.android_resolutions,
        }),
        "resolutions" => json!({
            "desktop": catalog.presets.desktop_resolutions,
            "android": catalog.presets.android_resolutions,
        }),
        "cpu_threads" | "cpu" => json!({
            "count": catalog.presets.cpu_threads.len(),
            "items": catalog.presets.cpu_threads,
        }),
        "ram_options" | "ram" => json!({
            "count": catalog.presets.ram_options.len(),
            "items": catalog.presets.ram_options,
        }),
        "os_presets" | "os" => json!({
            "count": catalog.presets.os_presets.len(),
            "items": catalog.presets.os_presets,
        }),
        "default_bookmarks" | "bookmarks" => json!({
            "count": catalog.presets.default_bookmarks.len(),
            "items": catalog.presets.default_bookmarks,
        }),
        "geo_accuracy_steps" | "geo" => json!({
            "count": catalog.presets.geo_accuracy_steps.len(),
            "items": catalog.presets.geo_accuracy_steps,
        }),
        "columns" => json!({
            "count": catalog.presets.columns.len(),
            "items": catalog.presets.columns,
        }),
        "start_url_modes" => json!({
            "count": catalog.presets.start_url_modes.len(),
            "items": catalog.presets.start_url_modes,
        }),
        "proxy_types" => json!({
            "count": catalog.presets.proxy_types.len(),
            "items": catalog.presets.proxy_types,
        }),
        "presets" => serde_json::to_value(&catalog.presets)?,
        _ => return Err(CatalogError::UnknownSection(name.to_owned())),
    };
    Ok(value)
}
