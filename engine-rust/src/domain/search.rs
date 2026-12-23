//! Pure, secret-free quick search for the workspace and Command Palette.

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const MAX_QUERY_BYTES: usize = 256;
pub const MAX_RESULTS_PER_KIND: usize = 50;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProfileSearchHit {
    pub id: String,
    pub name: String,
    pub folder: String,
    pub tags: Vec<String>,
    pub engine: String,
    pub status: String,
    pub score: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProxySearchHit {
    pub id: String,
    pub label: String,
    pub host: String,
    pub country: String,
    pub status: String,
    pub score: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionSearchHit {
    pub id: String,
    pub label: String,
    pub keywords: Vec<String>,
    pub surface: String,
    pub score: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceSearchResponse {
    pub query: String,
    pub truncated: bool,
    pub profiles: Vec<ProfileSearchHit>,
    pub proxies: Vec<ProxySearchHit>,
    pub actions: Vec<ActionSearchHit>,
    pub total_hits: usize,
}

struct BuiltinAction {
    id: &'static str,
    label: &'static str,
    keywords: &'static [&'static str],
    surface: &'static str,
}

const BUILTIN_ACTIONS: &[BuiltinAction] = &[
    BuiltinAction {
        id: "new-profile",
        label: "New profile",
        keywords: &["create", "add", "profile", "browser"],
        surface: "profiles",
    },
    BuiltinAction {
        id: "proxy-pool",
        label: "Proxy pool",
        keywords: &["proxy", "proxies", "network", "ip"],
        surface: "proxies",
    },
    BuiltinAction {
        id: "health",
        label: "Health",
        keywords: &["audit", "diagnostics", "check", "collisions"],
        surface: "health",
    },
    BuiltinAction {
        id: "settings",
        label: "Settings",
        keywords: &["preferences", "config", "updates", "scrapling"],
        surface: "settings",
    },
    BuiltinAction {
        id: "trash",
        label: "Trash",
        keywords: &["deleted", "restore", "recover", "bin"],
        surface: "trash",
    },
    BuiltinAction {
        id: "help-donate",
        label: "Help & Donate",
        keywords: &["support", "donate", "wallet", "docs", "links"],
        surface: "help-donate",
    },
    BuiltinAction {
        id: "toggle-theme",
        label: "Toggle theme",
        keywords: &["dark", "light", "appearance", "mode"],
        surface: "theme",
    },
    BuiltinAction {
        id: "refresh",
        label: "Refresh",
        keywords: &["reload", "sync", "update"],
        surface: "workspace",
    },
];

fn truncate_utf8(input: &str, max_bytes: usize) -> (&str, bool) {
    if input.len() <= max_bytes {
        return (input, false);
    }
    let mut end = max_bytes;
    while end > 0 && !input.is_char_boundary(end) {
        end -= 1;
    }
    (&input[..end], true)
}

fn str_val(obj: &Value, key: &str) -> String {
    obj.get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_owned()
}

fn tags_val(obj: &Value) -> Vec<String> {
    obj.get("tags")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn contains_ascii_ci(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.len() > haystack.len() {
        return false;
    }
    haystack
        .windows(needle.len())
        .any(|win| win.eq_ignore_ascii_case(needle))
}

fn match_field(
    field: &str,
    needle: &str,
    exact_score: u16,
    prefix_score: u16,
    sub_score: u16,
) -> u16 {
    if field.is_ascii() && needle.is_ascii() {
        let fb = field.as_bytes();
        let nb = needle.as_bytes();
        if fb.eq_ignore_ascii_case(nb) {
            return exact_score;
        }
        if fb.len() >= nb.len() && fb[..nb.len()].eq_ignore_ascii_case(nb) {
            return prefix_score;
        }
        if contains_ascii_ci(fb, nb) {
            return sub_score;
        }
        return 0;
    }
    let low = field.to_lowercase();
    if low == needle {
        exact_score
    } else if low.starts_with(needle) {
        prefix_score
    } else if low.contains(needle) {
        sub_score
    } else {
        0
    }
}

fn match_score(needle: &str, primary: &[&str], secondary: &[&str]) -> u16 {
    if needle.is_empty() {
        return 1;
    }
    let mut best = 0u16;
    for field in primary {
        if field.is_empty() {
            continue;
        }
        let s = match_field(field, needle, 100, 80, 55);
        if s == 100 {
            return 100;
        }
        best = best.max(s);
    }
    for field in secondary {
        if field.is_empty() {
            continue;
        }
        best = best.max(match_field(field, needle, 45, 40, 30));
    }
    best
}

/// Search safe, non-secret workspace fields across profiles, proxies, and actions.
///
/// Only explicit allowlisted fields are inspected. Secret fields (`password`,
/// `token`, `cookie`, `secret`, `key`) are never read or returned.
pub fn search_workspace(
    query: &str,
    profiles: &[Value],
    proxies: &[Value],
) -> WorkspaceSearchResponse {
    let trimmed = query.trim();
    let (capped, truncated) = truncate_utf8(trimmed, MAX_QUERY_BYTES);
    let needle = capped.to_lowercase();

    let mut profile_hits = Vec::new();
    for item in profiles {
        if !item.is_object() {
            continue;
        }
        let id = str_val(item, "id");
        let name = str_val(item, "name");
        let folder = str_val(item, "folder");
        let tags = tags_val(item);
        let engine = str_val(item, "engine");
        let status = str_val(item, "status");
        let mut secondary: Vec<&str> = vec![folder.as_str(), engine.as_str(), status.as_str()];
        for tag in &tags {
            secondary.push(tag.as_str());
        }
        let score = match_score(&needle, &[id.as_str(), name.as_str()], &secondary);
        if score > 0 {
            profile_hits.push(ProfileSearchHit {
                id,
                name,
                folder,
                tags,
                engine,
                status,
                score,
            });
        }
    }
    profile_hits.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.name.cmp(&b.name))
            .then_with(|| a.id.cmp(&b.id))
    });
    profile_hits.truncate(MAX_RESULTS_PER_KIND);

    let mut proxy_hits = Vec::new();
    for item in proxies {
        if !item.is_object() {
            continue;
        }
        let id = str_val(item, "id");
        let label = str_val(item, "label");
        let host = str_val(item, "host");
        let country = str_val(item, "country");
        let status = str_val(item, "status");
        let score = match_score(
            &needle,
            &[id.as_str(), label.as_str()],
            &[host.as_str(), country.as_str(), status.as_str()],
        );
        if score > 0 {
            proxy_hits.push(ProxySearchHit {
                id,
                label,
                host,
                country,
                status,
                score,
            });
        }
    }
    proxy_hits.sort_by(|a, b| {
        b.score
            .cmp(&a.score)
            .then_with(|| a.label.cmp(&b.label))
            .then_with(|| a.id.cmp(&b.id))
    });
    proxy_hits.truncate(MAX_RESULTS_PER_KIND);

    let mut action_hits = Vec::new();
    for action in BUILTIN_ACTIONS {
        let score = match_score(&needle, &[action.label, action.id], action.keywords);
        if score > 0 {
            action_hits.push(ActionSearchHit {
                id: action.id.to_owned(),
                label: action.label.to_owned(),
                keywords: action.keywords.iter().map(|k| (*k).to_owned()).collect(),
                surface: action.surface.to_owned(),
                score,
            });
        }
    }
    action_hits.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.label.cmp(&b.label)));

    let total_hits = profile_hits.len() + proxy_hits.len() + action_hits.len();
    WorkspaceSearchResponse {
        query: capped.to_owned(),
        truncated,
        profiles: profile_hits,
        proxies: proxy_hits,
        actions: action_hits,
        total_hits,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn sample_profiles() -> Vec<Value> {
        vec![
            json!({
                "id": "p-alpha",
                "name": "Alpha Shop",
                "folder": "Retail",
                "tags": ["vip", "eu"],
                "engine": "camoufox",
                "status": "running",
                "password": "hidden-password-token",
                "token": "bearer-xyz",
                "cookie": "sid=secretcookie",
                "secret": "top-secret-val",
                "key": "private-key-val"
            }),
            json!({
                "id": "p-beta",
                "name": "Beta Ops",
                "folder": "QA",
                "tags": ["smoke"],
                "engine": "playwright",
                "status": "stopped"
            }),
        ]
    }

    fn sample_proxies() -> Vec<Value> {
        vec![json!({
            "id": "px-de",
            "label": "Frankfurt Exit",
            "host": "de.example.net",
            "country": "DE",
            "status": "healthy",
            "password": "proxy-secret-password",
            "key": "proxy-api-key"
        })]
    }

    #[test]
    fn matches_case_insensitively_across_safe_fields() {
        let profiles = sample_profiles();
        let proxies = sample_proxies();

        let by_tag = search_workspace("  VIP  ", &profiles, &proxies);
        assert_eq!(by_tag.query, "VIP");
        assert_eq!(by_tag.profiles.len(), 1);
        assert_eq!(by_tag.profiles[0].id, "p-alpha");

        let by_engine = search_workspace("CAMOUFOX", &profiles, &proxies);
        assert_eq!(by_engine.profiles.len(), 1);
        assert_eq!(by_engine.profiles[0].id, "p-alpha");

        let by_country = search_workspace("de.example", &profiles, &proxies);
        assert_eq!(by_country.proxies.len(), 1);
        assert_eq!(by_country.proxies[0].id, "px-de");
    }

    #[test]
    fn built_in_actions_are_present_and_searchable() {
        let all = search_workspace("", &sample_profiles(), &sample_proxies());
        let labels: Vec<&str> = all.actions.iter().map(|a| a.label.as_str()).collect();
        for expected in [
            "New profile",
            "Proxy pool",
            "Health",
            "Settings",
            "Trash",
            "Help & Donate",
            "Toggle theme",
            "Refresh",
        ] {
            assert!(labels.contains(&expected), "missing action {expected}");
        }

        let donate = search_workspace("donate", &[], &[]);
        assert_eq!(donate.actions.len(), 1);
        assert_eq!(donate.actions[0].label, "Help & Donate");
    }

    #[test]
    fn never_matches_or_exposes_secret_fields() {
        let profiles = sample_profiles();
        let proxies = sample_proxies();
        for term in [
            "hidden-password-token",
            "bearer-xyz",
            "secretcookie",
            "top-secret-val",
            "private-key-val",
            "proxy-secret-password",
            "proxy-api-key",
        ] {
            let res = search_workspace(term, &profiles, &proxies);
            assert_eq!(res.total_hits, 0, "blocked field term unexpectedly matched");
        }
    }

    #[test]
    fn trims_and_caps_query_at_256_bytes_on_char_boundary() {
        let long_ascii = format!("  {}  ", "a".repeat(300));
        let res = search_workspace(&long_ascii, &[], &[]);
        assert!(res.truncated);
        assert_eq!(res.query.len(), MAX_QUERY_BYTES);

        let multi = "é".repeat(150);
        let res_utf8 = search_workspace(&multi, &[], &[]);
        assert!(res_utf8.truncated);
        assert!(res_utf8.query.len() <= MAX_QUERY_BYTES);
        assert!(res_utf8.query.is_char_boundary(res_utf8.query.len()));
    }
}
