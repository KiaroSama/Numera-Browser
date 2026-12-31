//! JSON-in/JSON-out WebAssembly API exposing the pure-Rust `numera-dashboard`
//! domain model, catalogs, coherence/audit engine, batch generator, and helpers
//! to the Next.js TypeScript frontend with zero duplicated logic.
use crate::{catalogs, model, updates};
use serde_json::{Value, json};
use wasm_bindgen::prelude::*;

fn to_json(value: &Value) -> String {
    serde_json::to_string(value).unwrap_or_else(|_| "null".into())
}

fn parse_val(raw: &str) -> Value {
    serde_json::from_str(raw).unwrap_or(Value::Null)
}

#[wasm_bindgen]
pub fn core_metadata() -> String {
    let os_presets: Vec<Value> = model::OS_PRESETS
        .iter()
        .map(|(id, label, base)| json!({ "id": id, "label": label, "base": base }))
        .collect();
    let engines: Vec<Value> = model::ENGINES
        .iter()
        .map(|(id, label)| json!({ "id": id, "label": label }))
        .collect();
    let locales: Vec<Value> = model::LOCALES
        .iter()
        .map(|(code, tz)| json!({ "code": code, "timezone": tz }))
        .collect();
    let col_groups: Vec<Value> = catalogs::COLUMN_GROUPS
        .iter()
        .map(|(group, cols)| {
            let items: Vec<Value> = cols
                .iter()
                .map(|(id, label)| json!({ "id": id, "label": label }))
                .collect();
            json!({ "group": group, "columns": items })
        })
        .collect();
    to_json(&json!({
        "version": env!("CARGO_PKG_VERSION"),
        "os": model::OS,
        "osPresets": os_presets,
        "engines": engines,
        "proxyFormats": model::PROXY_FORMATS,
        "locales": locales,
        "countries": model::COUNTRIES,
        "versions": model::VERSIONS,
        "columnGroups": col_groups,
        "processorGens": catalogs::PROCESSOR_GENS,
        "updateStates": updates::STATES,
    }))
}

#[wasm_bindgen]
pub fn core_catalogs() -> String {
    let langs: Vec<Value> = catalogs::languages()
        .iter()
        .map(|l| json!({ "code": l.code, "label": l.label }))
        .collect();
    let tzs: Vec<Value> = catalogs::timezones()
        .iter()
        .map(|t| json!({ "id": t.id, "offset": t.offset }))
        .collect();
    let presets = catalogs::presets();
    to_json(&json!({
        "languages": langs,
        "timezones": tzs,
        "fonts": catalogs::fonts(),
        "webgl": catalogs::webgl_map(),
        "presets": {
            "browserVersions": presets.browser_versions,
            "desktopResolutions": presets.desktop_resolutions,
            "androidResolutions": presets.android_resolutions,
            "cpuThreads": presets.cpu_threads,
            "ramOptions": presets.ram_options,
            "geoAccuracySteps": presets.geo_accuracy_steps,
            "startUrlModes": presets.start_url_modes,
            "defaultBookmarks": presets.default_bookmarks,
            "columns": presets.columns,
        },
    }))
}

#[wasm_bindgen]
pub fn core_new_profile(folder: &str, engine: &str) -> String {
    to_json(&model::new_profile(folder, engine))
}

#[wasm_bindgen]
pub fn core_demo_profiles() -> String {
    to_json(&Value::Array(model::demo_profiles()))
}

#[wasm_bindgen]
pub fn core_audit_profile(profile_json: &str) -> String {
    let p = parse_val(profile_json);
    to_json(&model::local_audit(&p))
}

#[wasm_bindgen]
pub fn core_coherence(profile_json: &str) -> String {
    let p = parse_val(profile_json);
    to_json(&json!(model::coherence(&p)))
}

#[wasm_bindgen]
pub fn core_regenerate_fingerprint(profile_json: &str) -> String {
    let mut p = parse_val(profile_json);
    model::regenerate_fingerprint(&mut p);
    to_json(&p)
}

#[wasm_bindgen]
pub fn core_apply_os_preset(profile_json: &str, preset: &str) -> String {
    let mut p = parse_val(profile_json);
    model::apply_os_preset(&mut p, preset);
    to_json(&p)
}

#[wasm_bindgen]
pub fn core_change_os(profile_json: &str, os: &str) -> String {
    let mut p = parse_val(profile_json);
    model::change_os(&mut p, os);
    to_json(&p)
}

#[wasm_bindgen]
pub fn core_change_locale(profile_json: &str, locale: &str) -> String {
    let mut p = parse_val(profile_json);
    model::change_locale(&mut p, locale);
    to_json(&p)
}

#[wasm_bindgen]
pub fn core_format_accept_language(codes_json: &str) -> String {
    let codes: Vec<String> = serde_json::from_str(codes_json).unwrap_or_default();
    catalogs::format_accept_language(&codes)
}

#[wasm_bindgen]
pub fn core_webgl_renderers(vendor: &str) -> String {
    to_json(&json!(catalogs::webgl_renderers(vendor)))
}

#[wasm_bindgen]
pub fn core_profile_write(base_json: &str, draft_json: &str) -> String {
    let base = parse_val(base_json);
    let draft = parse_val(draft_json);
    to_json(&model::profile_write(&base, &draft))
}

#[wasm_bindgen]
pub fn core_next_profile_name(profiles_json: &str) -> String {
    let profiles: Vec<Value> = serde_json::from_str(profiles_json).unwrap_or_default();
    model::next_profile_name(&profiles)
}

#[wasm_bindgen]
pub fn core_format_bytes(n: f64) -> String {
    updates::bytes(n.max(0.0) as u64)
}

#[wasm_bindgen]
pub fn core_os_hardware(os: &str) -> String {
    to_json(&json!({
        "gpus": model::gpus(os),
        "screens": model::screens(os),
        "cores": model::cores(os),
        "ram": model::ram(os),
        "fonts": model::font_hints(os),
    }))
}

#[wasm_bindgen]
pub fn core_build_batch(config_json: &str, folder: &str) -> String {
    let cfg = parse_val(config_json);
    let mut batch = model::Batch::default();
    if let Some(n) = cfg["count"].as_u64() {
        batch.count = n.clamp(1, 500) as usize;
    }
    if let Some(prefix) = cfg["prefix"].as_str() {
        batch.prefix = prefix.into();
    }
    if let Some(engine) = cfg["engine"].as_str() {
        batch.engine = engine.into();
    }
    if let Some(arr) = cfg["os"].as_array() {
        let vals: Vec<String> = arr
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        if !vals.is_empty() {
            batch.os = vals;
        }
    }
    if let Some(arr) = cfg["countries"].as_array() {
        let vals: Vec<String> = arr
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        if !vals.is_empty() {
            batch.countries = vals;
        }
    }
    if let Some(arr) = cfg["versions"].as_array() {
        let vals: Vec<String> = arr
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
        if !vals.is_empty() {
            batch.versions = vals;
        }
    }
    if let Some(r) = cfg["randomize"].as_bool() {
        batch.randomize = r;
    }
    let mut seed: u64 = cfg["seed"].as_u64().unwrap_or(0x9e37_79b9_7f4a_7c15);
    let profiles = batch.build(folder, |n| {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        if n == 0 {
            0
        } else {
            ((seed >> 33) as usize) % n
        }
    });
    to_json(&Value::Array(profiles))
}
