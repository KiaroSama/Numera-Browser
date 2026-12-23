//! Cross-field fingerprint consistency auditor.
//!
//! Pure, read-only checks that score a saved profile record without mutating it
//! or launching a browser.

use crate::{devices::catalog, validation_identity::valid_mac_address};
use chrono::{SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AuditSeverity {
    Error,
    Warn,
    Info,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AuditGrade {
    Good,
    Warn,
    Risk,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditFinding {
    pub code: String,
    pub severity: AuditSeverity,
    pub field: String,
    pub message: String,
    pub suggestion: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FingerprintAuditReport {
    pub profile_id: String,
    pub score: u8,
    pub grade: AuditGrade,
    pub findings: Vec<AuditFinding>,
    pub checked_at: String,
}

/// `(country_iso2, tz_prefixes, tz_exact, expected_languages)`
type CountryRule = (
    &'static str,
    &'static [&'static str],
    &'static [&'static str],
    &'static [&'static str],
);

const COUNTRY_RULES: &[CountryRule] = &[
    ("US", &["America/", "Pacific/Honolulu"], &[], &["en", "es"]),
    ("GB", &[], &["Europe/London", "Europe/Belfast"], &["en"]),
    ("CA", &["America/"], &[], &["en", "fr"]),
    ("AU", &["Australia/"], &[], &["en"]),
    (
        "DE",
        &[],
        &["Europe/Berlin", "Europe/Busingen"],
        &["de", "en"],
    ),
    ("FR", &[], &["Europe/Paris"], &["fr", "en"]),
    (
        "ES",
        &[],
        &["Europe/Madrid", "Atlantic/Canary", "Africa/Ceuta"],
        &["es", "ca", "en"],
    ),
    ("IT", &[], &["Europe/Rome"], &["it", "en"]),
    ("NL", &[], &["Europe/Amsterdam"], &["nl", "en"]),
    ("BE", &[], &["Europe/Brussels"], &["nl", "fr", "de", "en"]),
    (
        "TR",
        &[],
        &["Europe/Istanbul", "Asia/Istanbul"],
        &["tr", "en"],
    ),
    ("PK", &[], &["Asia/Karachi"], &["en", "ur"]),
    ("IN", &[], &["Asia/Kolkata", "Asia/Calcutta"], &["en", "hi"]),
    ("IR", &[], &["Asia/Tehran"], &["fa", "en"]),
    ("JP", &[], &["Asia/Tokyo"], &["ja", "en"]),
    ("KR", &[], &["Asia/Seoul"], &["ko", "en"]),
    (
        "CN",
        &["Asia/Shanghai", "Asia/Urumqi"],
        &["Asia/Chongqing", "Asia/Chungking"],
        &["zh", "en"],
    ),
    ("BR", &["America/"], &[], &["pt", "en"]),
    (
        "RU",
        &["Europe/Moscow", "Europe/Samara", "Asia/"],
        &["Europe/Kaliningrad", "Europe/Volgograd"],
        &["ru", "en"],
    ),
    ("PL", &[], &["Europe/Warsaw"], &["pl", "en"]),
    ("SE", &[], &["Europe/Stockholm"], &["sv", "en"]),
    ("NO", &[], &["Europe/Oslo"], &["nb", "nn", "no", "en"]),
    ("CH", &[], &["Europe/Zurich"], &["de", "fr", "it", "en"]),
    ("SG", &[], &["Asia/Singapore"], &["en", "zh", "ms", "ta"]),
    ("AE", &[], &["Asia/Dubai"], &["ar", "en"]),
    (
        "UA",
        &[],
        &["Europe/Kyiv", "Europe/Kiev"],
        &["uk", "ru", "en"],
    ),
];

const HEADLESS_GPU_MARKERS: &[&str] = &[
    "swiftshader",
    "llvmpipe",
    "softpipe",
    "software rasterizer",
    "microsoft basic render driver",
    "mesa offscreen",
];

fn str_field<'a>(primary: &'a Value, fallback: &'a Value, key: &str) -> &'a str {
    primary
        .get(key)
        .and_then(Value::as_str)
        .or_else(|| fallback.get(key).and_then(Value::as_str))
        .unwrap_or("")
        .trim()
}

fn i64_field(primary: &Value, fallback: &Value, key: &str) -> Option<i64> {
    primary
        .get(key)
        .and_then(Value::as_i64)
        .or_else(|| fallback.get(key).and_then(Value::as_i64))
}

fn bool_field(primary: &Value, fallback: &Value, key: &str) -> Option<bool> {
    primary
        .get(key)
        .and_then(Value::as_bool)
        .or_else(|| fallback.get(key).and_then(Value::as_bool))
}

fn push_finding(
    findings: &mut Vec<AuditFinding>,
    code: &str,
    severity: AuditSeverity,
    field: &str,
    message: impl Into<String>,
    suggestion: impl Into<String>,
) {
    findings.push(AuditFinding {
        code: code.to_owned(),
        severity,
        field: field.to_owned(),
        message: message.into(),
        suggestion: suggestion.into(),
    });
}

fn is_mobile_os(os: &str) -> bool {
    matches!(os, "android" | "ios")
}

fn normalize_country(raw: &str) -> String {
    let upper = raw.trim().to_ascii_uppercase();
    if upper == "UK" {
        "GB".to_owned()
    } else {
        upper
    }
}

fn canonical_tz_matches(tz: &str, expected: &str) -> bool {
    if tz.eq_ignore_ascii_case(expected) {
        return true;
    }
    if let Ok(root) = catalog()
        && let Some(alias) = root["catalog"]["TZ_ALIASES"]
            .get(tz.to_ascii_lowercase())
            .and_then(Value::as_str)
        && alias.eq_ignore_ascii_case(expected)
    {
        return true;
    }
    false
}

fn primary_language_subtag(profile: &Value, fp: &Value) -> Option<String> {
    if let Some(first) = fp
        .get("languages")
        .or_else(|| profile.get("languages"))
        .and_then(Value::as_array)
        .and_then(|arr| arr.first())
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return Some(first.split(['-', '_']).next()?.to_ascii_lowercase());
    }
    let locale = str_field(fp, profile, "locale");
    (!locale.is_empty())
        .then(|| locale.split(['-', '_']).next())
        .flatten()
        .map(str::to_ascii_lowercase)
}

fn check_os_and_ua(os: &str, ua: &str, findings: &mut Vec<AuditFinding>) {
    if ua.is_empty() {
        push_finding(
            findings,
            "ua_missing",
            AuditSeverity::Warn,
            "user_agent",
            "User-Agent string is empty.",
            "Set a User-Agent matching the profile operating system.",
        );
        return;
    }
    let l = ua.to_ascii_lowercase();
    let expected = match os {
        "windows" => {
            l.contains("windows nt")
                && !l.contains("android")
                && !l.contains("iphone")
                && !l.contains("ipad")
        }
        "macos" => {
            (l.contains("macintosh") || l.contains("mac os x"))
                && !l.contains("windows nt")
                && !l.contains("android")
                && !l.contains("iphone")
                && !l.contains("ipad")
        }
        "linux" => {
            (l.contains("x11") || l.contains("linux"))
                && !l.contains("windows nt")
                && !l.contains("mac os x")
                && !l.contains("android")
                && !l.contains("iphone")
        }
        "android" => l.contains("android"),
        "ios" => l.contains("iphone") || l.contains("ipad") || l.contains("cpu os"),
        _ => true,
    };
    if !expected {
        push_finding(
            findings,
            "os_ua_mismatch",
            AuditSeverity::Error,
            "user_agent",
            format!("User-Agent tokens conflict with declared OS '{os}'."),
            format!("Regenerate user_agent so its OS token matches '{os}'."),
        );
    }
}

fn check_os_and_platform(os: &str, platform: &str, findings: &mut Vec<AuditFinding>) {
    if platform.is_empty() {
        push_finding(
            findings,
            "platform_missing",
            AuditSeverity::Warn,
            "platform",
            "navigator.platform is empty.",
            "Set platform to match the declared operating system.",
        );
        return;
    }
    let l = platform.to_ascii_lowercase();
    let ok = match os {
        "windows" => matches!(l.as_str(), "win32" | "win64"),
        "macos" => matches!(l.as_str(), "macintel" | "macarm64"),
        "linux" => l.contains("linux") && !l.contains("armv") && !l.contains("aarch64"),
        "android" => {
            l.contains("android") || l.contains("linux armv") || l.contains("linux aarch64")
        }
        "ios" => matches!(l.as_str(), "iphone" | "ipad"),
        _ => true,
    };
    if !ok {
        let suggestion = match os {
            "windows" => "Use 'Win32' for Windows profiles.",
            "macos" => "Use 'MacIntel' for macOS profiles.",
            "linux" => "Use 'Linux x86_64' for Linux desktop profiles.",
            "android" => "Use 'Linux armv8l' or 'Linux aarch64' for Android profiles.",
            "ios" => "Use 'iPhone' or 'iPad' for iOS profiles.",
            _ => "Align navigator.platform with the declared OS.",
        };
        push_finding(
            findings,
            "os_platform_mismatch",
            AuditSeverity::Error,
            "platform",
            format!("Platform '{platform}' does not match OS '{os}'."),
            suggestion,
        );
    }
}

fn check_webgl(os: &str, vendor: &str, renderer: &str, findings: &mut Vec<AuditFinding>) {
    if vendor.is_empty() && renderer.is_empty() {
        push_finding(
            findings,
            "webgl_missing",
            AuditSeverity::Info,
            "webgl_renderer",
            "WebGL vendor and renderer are empty.",
            "Provide a realistic GPU vendor/renderer pair for the declared OS.",
        );
        return;
    }
    let v = vendor.to_ascii_lowercase();
    let r = renderer.to_ascii_lowercase();
    if HEADLESS_GPU_MARKERS.iter().any(|m| r.contains(m)) {
        push_finding(
            findings,
            "webgl_headless_leak",
            AuditSeverity::Error,
            "webgl_renderer",
            format!("Software/headless WebGL renderer detected: '{renderer}'."),
            "Replace with a hardware GPU renderer string matching the target OS.",
        );
    }
    let apple_gpu = v.contains("apple")
        || r.contains("apple gpu")
        || r.contains("apple m1")
        || r.contains("apple m2")
        || r.contains("apple m3")
        || r.contains("apple m4");
    let d3d = r.contains("direct3d") || r.contains("d3d11") || r.contains("d3d9");
    let mobile_gpu = r.contains("adreno") || r.contains("mali") || r.contains("powervr");

    if apple_gpu && !matches!(os, "macos" | "ios") {
        push_finding(
            findings,
            "webgl_os_mismatch",
            AuditSeverity::Error,
            "webgl_renderer",
            format!("Apple GPU ('{vendor}' / '{renderer}') is inconsistent with OS '{os}'."),
            format!("Choose a GPU vendor and renderer native to '{os}'."),
        );
    } else if d3d && os != "windows" {
        push_finding(
            findings,
            "webgl_os_mismatch",
            AuditSeverity::Error,
            "webgl_renderer",
            format!("Direct3D WebGL renderer ('{renderer}') is Windows-only, not '{os}'."),
            format!("Use an OpenGL/Metal/GLES renderer appropriate for '{os}'."),
        );
    } else if mobile_gpu && !is_mobile_os(os) {
        push_finding(
            findings,
            "webgl_os_mismatch",
            AuditSeverity::Warn,
            "webgl_renderer",
            format!("Mobile GPU ('{renderer}') paired with desktop OS '{os}'."),
            "Use a desktop GPU renderer (Intel, NVIDIA, AMD, or Apple M-series).",
        );
    } else if os == "ios" && (r.contains("nvidia") || r.contains("radeon")) {
        push_finding(
            findings,
            "webgl_os_mismatch",
            AuditSeverity::Error,
            "webgl_renderer",
            format!("Desktop GPU ('{renderer}') is inconsistent with iOS."),
            "Use 'Apple Inc.' and 'Apple GPU' for iOS profiles.",
        );
    }
}

fn check_screen_and_mobile(
    os: &str,
    is_mobile: Option<bool>,
    screen_w: Option<i64>,
    screen_h: Option<i64>,
    findings: &mut Vec<AuditFinding>,
) {
    let mobile_os = is_mobile_os(os);
    if let Some(flag) = is_mobile
        && flag != mobile_os
    {
        push_finding(
            findings,
            "mobile_flag_mismatch",
            AuditSeverity::Warn,
            "is_mobile",
            format!("is_mobile={flag} conflicts with OS '{os}'."),
            format!("Set is_mobile={mobile_os} to match '{os}'."),
        );
    }
    if let (Some(w), Some(h)) = (screen_w, screen_h) {
        if w <= 0 || h <= 0 {
            push_finding(
                findings,
                "screen_invalid",
                AuditSeverity::Error,
                "screen_width",
                format!("Screen dimensions {w}x{h} must be positive."),
                "Set positive screen_width and screen_height values.",
            );
        } else if mobile_os && w.max(h) >= 1200 && w.min(h) >= 700 {
            push_finding(
                findings,
                "mobile_screen_desktop",
                AuditSeverity::Warn,
                "screen_width",
                format!("Mobile OS '{os}' uses desktop screen resolution {w}x{h}."),
                "Use a realistic phone viewport such as 390x844 or 412x915.",
            );
        } else if !mobile_os && w <= 500 && h <= 1000 {
            push_finding(
                findings,
                "desktop_screen_mobile",
                AuditSeverity::Warn,
                "screen_width",
                format!("Desktop OS '{os}' uses phone-sized screen resolution {w}x{h}."),
                "Use a realistic desktop resolution such as 1920x1080 or 1440x900.",
            );
        }
    }
}

fn check_camoufox(
    engine: &str,
    os: &str,
    is_mobile: Option<bool>,
    findings: &mut Vec<AuditFinding>,
) {
    if engine == "camoufox" && (is_mobile_os(os) || is_mobile == Some(true)) {
        push_finding(
            findings,
            "camoufox_mobile_unsupported",
            AuditSeverity::Error,
            "engine",
            format!("Camoufox is desktop-only and cannot faithfully emulate OS '{os}'."),
            "Switch OS to windows/macos/linux, or use a Chromium-based engine for mobile profiles.",
        );
    }
}

fn check_proxy_geo(
    fp: &Value,
    profile: &Value,
    proxy_country: Option<&str>,
    findings: &mut Vec<AuditFinding>,
) {
    let Some(raw) = proxy_country
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| profile.pointer("/proxy/country").and_then(Value::as_str))
        .map(str::trim)
        .filter(|s| !s.is_empty())
    else {
        return;
    };
    let country = normalize_country(raw);
    let Some(&(_, tz_prefixes, tz_exact, langs)) = COUNTRY_RULES.iter().find(|r| r.0 == country)
    else {
        return;
    };
    let tz = str_field(fp, profile, "timezone");
    if !tz.is_empty() {
        let tz_ok = tz_exact.iter().any(|c| canonical_tz_matches(tz, c))
            || tz_prefixes
                .iter()
                .any(|p| tz.to_ascii_lowercase().starts_with(&p.to_ascii_lowercase()));
        if !tz_ok {
            push_finding(
                findings,
                "proxy_timezone_mismatch",
                AuditSeverity::Warn,
                "timezone",
                format!("Timezone '{tz}' does not match proxy GeoIP country '{country}'."),
                format!("Update timezone to match the exit IP country '{country}'."),
            );
        }
    }
    if let Some(lang) = primary_language_subtag(profile, fp)
        && !langs.contains(&lang.as_str())
    {
        push_finding(
            findings,
            "proxy_language_mismatch",
            AuditSeverity::Warn,
            "locale",
            format!("Primary language '{lang}' is uncommon for proxy country '{country}'."),
            format!("Align locale and languages with proxy country '{country}'."),
        );
    }
}

fn check_mac_address(fp: &Value, profile: &Value, findings: &mut Vec<AuditFinding>) {
    if str_field(fp, profile, "mac_address_mode").eq_ignore_ascii_case("off") {
        return;
    }
    let mac = str_field(fp, profile, "mac_address");
    if mac.is_empty() {
        return;
    }
    if !valid_mac_address(mac) {
        push_finding(
            findings,
            "mac_address_invalid",
            AuditSeverity::Error,
            "mac_address",
            format!("MAC address '{mac}' is not formatted as uppercase XX:XX:XX:XX:XX:XX."),
            "Use six uppercase colon-separated hex octets (for example, 02:1A:2B:3C:4D:5E).",
        );
        return;
    }
    if let Ok(first_octet) = u8::from_str_radix(&mac[..2], 16)
        && ((first_octet & 0x01) != 0 || (first_octet & 0x02) == 0)
    {
        push_finding(
            findings,
            "mac_address_not_local_unicast",
            AuditSeverity::Warn,
            "mac_address",
            format!("MAC address '{mac}' is not locally administered unicast."),
            "Set the first octet bits to (octet | 0x02) & 0xFE so the address is local unicast.",
        );
    }
}

fn compute_score(findings: &[AuditFinding]) -> (u8, AuditGrade) {
    let penalty: i32 = findings
        .iter()
        .map(|f| match f.severity {
            AuditSeverity::Error => 25,
            AuditSeverity::Warn => 10,
            AuditSeverity::Info => 3,
        })
        .sum();
    let score = (100 - penalty).clamp(0, 100) as u8;
    let grade = if score >= 85 {
        AuditGrade::Good
    } else if score >= 60 {
        AuditGrade::Warn
    } else {
        AuditGrade::Risk
    };
    (score, grade)
}

/// Audit a profile JSON value for cross-field fingerprint consistency.
///
/// Accepts either a nested engine record (`fingerprint: { ... }`) or a flat
/// dashboard record. Never mutates input or starts a browser process.
pub fn audit_profile_fingerprint(
    profile: &Value,
    proxy_country: Option<&str>,
) -> FingerprintAuditReport {
    let fp = profile
        .get("fingerprint")
        .filter(|v| v.is_object())
        .unwrap_or(profile);
    let profile_id = profile
        .get("id")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let os = str_field(fp, profile, "os").to_ascii_lowercase();
    let engine = profile
        .get("engine")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let ua = str_field(fp, profile, "user_agent");
    let platform = str_field(fp, profile, "platform");
    let vendor = str_field(fp, profile, "webgl_vendor");
    let renderer = str_field(fp, profile, "webgl_renderer");
    let is_mobile = bool_field(fp, profile, "is_mobile");
    let screen_w = i64_field(fp, profile, "screen_width");
    let screen_h = i64_field(fp, profile, "screen_height");

    let mut findings = Vec::new();
    if os.is_empty() {
        push_finding(
            &mut findings,
            "os_missing",
            AuditSeverity::Error,
            "os",
            "Profile OS is missing.",
            "Set os to one of windows, macos, linux, android, or ios.",
        );
    } else {
        check_os_and_ua(&os, ua, &mut findings);
        check_os_and_platform(&os, platform, &mut findings);
        check_webgl(&os, vendor, renderer, &mut findings);
        check_screen_and_mobile(&os, is_mobile, screen_w, screen_h, &mut findings);
        check_camoufox(&engine, &os, is_mobile, &mut findings);
    }
    check_proxy_geo(fp, profile, proxy_country, &mut findings);
    check_mac_address(fp, profile, &mut findings);

    let (score, grade) = compute_score(&findings);
    FingerprintAuditReport {
        profile_id,
        score,
        grade,
        findings,
        checked_at: Utc::now().to_rfc3339_opts(SecondsFormat::Secs, true),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn windows_profile() -> Value {
        json!({
            "id": "win-01", "engine": "playwright",
            "fingerprint": {
                "os": "windows",
                "user_agent": "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/128.0.0.0 Safari/537.36",
                "platform": "Win32",
                "webgl_vendor": "Google Inc. (Intel)",
                "webgl_renderer": "ANGLE (Intel, Intel(R) UHD Graphics 630 Direct3D11 vs_5_0 ps_5_0, D3D11)",
                "screen_width": 1920, "screen_height": 1080, "is_mobile": false,
                "locale": "en-US", "timezone": "America/New_York", "languages": ["en-US", "en"],
                "mac_address_mode": "generate", "mac_address": "02:AA:BB:CC:DD:EE"
            }
        })
    }

    fn linux_profile() -> Value {
        json!({
            "id": "lin-01", "engine": "camoufox",
            "fingerprint": {
                "os": "linux",
                "user_agent": "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 Chrome/128.0.0.0 Safari/537.36",
                "platform": "Linux x86_64",
                "webgl_vendor": "Google Inc. (Intel)",
                "webgl_renderer": "ANGLE (Intel, Mesa Intel(R) UHD Graphics (CML GT2), OpenGL 4.6)",
                "screen_width": 1920, "screen_height": 1080, "is_mobile": false,
                "locale": "de-DE", "timezone": "Europe/Berlin", "languages": ["de-DE", "de", "en"]
            }
        })
    }

    #[test]
    fn consistent_windows_and_linux_profiles_score_high() {
        let win = audit_profile_fingerprint(&windows_profile(), Some("US"));
        assert_eq!(win.profile_id, "win-01");
        assert!(win.score >= 95 && win.grade == AuditGrade::Good && win.findings.is_empty());

        let lin = audit_profile_fingerprint(&linux_profile(), Some("DE"));
        assert!(lin.score >= 95 && lin.grade == AuditGrade::Good && lin.findings.is_empty());
    }

    #[test]
    fn apple_gpu_on_windows_and_swiftshader_flag_errors() {
        let mut p = windows_profile();
        p["fingerprint"]["webgl_vendor"] = json!("Apple Inc.");
        p["fingerprint"]["webgl_renderer"] = json!("Apple GPU");
        let r = audit_profile_fingerprint(&p, Some("US"));
        assert!(
            r.findings
                .iter()
                .any(|f| f.code == "webgl_os_mismatch" && f.severity == AuditSeverity::Error)
        );
        assert!(r.score <= 75 && r.grade != AuditGrade::Good);

        let mut h = linux_profile();
        h["fingerprint"]["webgl_renderer"] = json!("Google SwiftShader");
        assert!(
            audit_profile_fingerprint(&h, None)
                .findings
                .iter()
                .any(|f| f.code == "webgl_headless_leak")
        );
    }

    #[test]
    fn camoufox_mobile_and_mobile_desktop_screen_flagged() {
        let cf = json!({
            "id": "cf-mob", "engine": "camoufox",
            "fingerprint": {
                "os": "android",
                "user_agent": "Mozilla/5.0 (Linux; Android 14; Pixel 8) Chrome/128.0.0.0 Mobile Safari/537.36",
                "platform": "Linux armv8l",
                "webgl_vendor": "Google Inc. (Qualcomm)",
                "webgl_renderer": "ANGLE (Qualcomm, Adreno (TM) 660, OpenGL ES 3.2)",
                "screen_width": 412, "screen_height": 915, "is_mobile": true
            }
        });
        assert!(
            audit_profile_fingerprint(&cf, None)
                .findings
                .iter()
                .any(|f| f.code == "camoufox_mobile_unsupported"
                    && f.severity == AuditSeverity::Error)
        );

        let mob = json!({
            "id": "mob-desk", "engine": "playwright", "os": "ios",
            "user_agent": "Mozilla/5.0 (iPhone; CPU iPhone OS 18_5 like Mac OS X) Safari/604.1",
            "platform": "iPhone", "webgl_vendor": "Apple Inc.", "webgl_renderer": "Apple GPU",
            "screen_width": 1920, "screen_height": 1080, "is_mobile": true
        });
        assert!(
            audit_profile_fingerprint(&mob, None)
                .findings
                .iter()
                .any(|f| f.code == "mobile_screen_desktop")
        );
    }

    #[test]
    fn proxy_mismatch_and_mac_validation_flagged() {
        let mut fr_win = windows_profile();
        fr_win["fingerprint"]["locale"] = json!("fr-FR");
        fr_win["fingerprint"]["languages"] = json!(["fr-FR", "fr"]);
        let geo = audit_profile_fingerprint(&fr_win, Some("JP"));
        assert!(
            geo.findings
                .iter()
                .any(|f| f.code == "proxy_timezone_mismatch")
        );
        assert!(
            geo.findings
                .iter()
                .any(|f| f.code == "proxy_language_mismatch")
        );
        assert_eq!(geo.grade, AuditGrade::Warn);

        let mut bad = windows_profile();
        bad["fingerprint"]["mac_address"] = json!("not-a-mac");
        assert!(
            audit_profile_fingerprint(&bad, None)
                .findings
                .iter()
                .any(|f| f.code == "mac_address_invalid")
        );

        let mut global = windows_profile();
        global["fingerprint"]["mac_address"] = json!("00:11:22:33:44:55");
        assert!(
            audit_profile_fingerprint(&global, None)
                .findings
                .iter()
                .any(|f| f.code == "mac_address_not_local_unicast")
        );

        let mut mcast = windows_profile();
        mcast["fingerprint"]["mac_address"] = json!("03:11:22:33:44:55");
        assert!(
            audit_profile_fingerprint(&mcast, None)
                .findings
                .iter()
                .any(|f| f.code == "mac_address_not_local_unicast")
        );
    }
}
