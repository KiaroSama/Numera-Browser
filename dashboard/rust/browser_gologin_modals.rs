//! Action handlers for GoLogin 4.61.0 modals, Pin/Unpin, Bulk Edits, and Default Profile Settings.
use super::*;
use crate::catalogs;

fn read_str_vec(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

pub(super) fn load_pinned() -> Vec<String> {
    window()
        .local_storage()
        .ok()
        .flatten()
        .and_then(|st| st.get_item("numera.pinnedProfiles").ok().flatten())
        .map(|raw| {
            raw.split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn save_pinned(ids: &[String]) {
    if let Ok(Some(st)) = window().local_storage() {
        if ids.is_empty() {
            let _ = st.remove_item("numera.pinnedProfiles");
        } else {
            let _ = st.set_item("numera.pinnedProfiles", &ids.join(","));
        }
    }
}

pub(super) async fn dispatch(act: &str, id: &str, a: &App) -> Result<bool, ApiError> {
    match act {
        "open-lang-modal" => {
            let target = id.to_owned();
            change(|app| {
                let (locale, ip_based) = if target == "drawer" {
                    let p = app
                        .profiles
                        .iter()
                        .find(|p| s(p, "id") == app.drawer_profile);
                    (
                        p.map(|p| s(p, "locale").to_owned())
                            .unwrap_or_else(|| "en-US".into()),
                        p.is_some_and(|p| strings(&p["ipBased"]).contains(&"languages".into())),
                    )
                } else if let Some(ed) = app.editor.as_ref() {
                    (
                        s(&ed.draft, "locale").to_owned(),
                        strings(&ed.draft["ipBased"]).contains(&"languages".into()),
                    )
                } else {
                    ("en-US".into(), false)
                };
                let mut selected = vec![];
                if !locale.trim().is_empty() {
                    for part in locale.split(',') {
                        let t = part.trim();
                        if !t.is_empty() && !selected.iter().any(|x| x == t) {
                            selected.push(t.to_owned());
                        }
                    }
                }
                if selected.is_empty() {
                    selected.push("en-US".into());
                }
                app.form = json!({
                    "langTarget": target,
                    "langSelected": selected,
                    "langQuery": "",
                    "langBasedOnIp": ip_based,
                });
                app.modal = "languages".into();
            });
        }
        "lang-modal-ip" => change(|app| {
            let on = app.form["langBasedOnIp"] == true;
            app.form["langBasedOnIp"] = json!(!on);
        }),
        "lang-toggle" => {
            let code = id.to_owned();
            change(|app| {
                let mut list = read_str_vec(&app.form["langSelected"]);
                if let Some(pos) = list.iter().position(|c| c == &code) {
                    list.remove(pos);
                } else {
                    list.push(code);
                }
                app.form["langSelected"] = json!(list);
            });
        }
        "lang-up" => {
            if let Ok(idx) = id.parse::<usize>()
                && idx > 0
            {
                change(|app| {
                    let mut list = read_str_vec(&app.form["langSelected"]);
                    if idx < list.len() {
                        list.swap(idx, idx - 1);
                        app.form["langSelected"] = json!(list);
                    }
                });
            }
        }
        "lang-down" => {
            if let Ok(idx) = id.parse::<usize>() {
                change(|app| {
                    let mut list = read_str_vec(&app.form["langSelected"]);
                    if idx + 1 < list.len() {
                        list.swap(idx, idx + 1);
                        app.form["langSelected"] = json!(list);
                    }
                });
            }
        }
        "lang-remove" => {
            if let Ok(idx) = id.parse::<usize>() {
                change(|app| {
                    let mut list = read_str_vec(&app.form["langSelected"]);
                    if idx < list.len() {
                        list.remove(idx);
                        app.form["langSelected"] = json!(list);
                    }
                });
            }
        }
        "lang-save" => {
            let target = s(&a.form, "langTarget").to_owned();
            let list = read_str_vec(&a.form["langSelected"]);
            let based_on_ip = a.form["langBasedOnIp"] == true;
            let primary = list.first().cloned().unwrap_or_else(|| "en-US".into());
            let header = catalogs::format_accept_language(&list);
            if target == "drawer" {
                let pid = a.drawer_profile.clone();
                if let Some(mut profile) = a.profiles.iter().find(|p| s(p, "id") == pid).cloned() {
                    let mut ip = strings(&profile["ipBased"]);
                    ip.retain(|k| k != "languages");
                    if based_on_ip {
                        ip.push("languages".into());
                    }
                    profile["ipBased"] = json!(ip);
                    profile["locale"] = json!(primary);
                    profile["acceptLanguage"] = json!(header);
                    if a.live() {
                        let _ =
                            request("PUT", &format!("/api/profiles/{pid}"), Some(profile)).await?;
                        refresh().await?;
                    } else {
                        change(|app| {
                            if let Some(slot) = app.profiles.iter_mut().find(|p| s(p, "id") == pid)
                            {
                                *slot = profile;
                            }
                        });
                    }
                }
            } else {
                change(|app| {
                    if let Some(ed) = app.editor.as_mut()
                        && ed.editable()
                    {
                        let mut ip = strings(&ed.draft["ipBased"]);
                        ip.retain(|k| k != "languages");
                        if based_on_ip {
                            ip.push("languages".into());
                        }
                        ed.set(&["ipBased".into()], json!(ip));
                        ed.set(&["locale".into()], json!(primary));
                        ed.draft["acceptLanguage"] = json!(header);
                    }
                });
            }
            change(|app| {
                app.modal.clear();
                app.say("Languages updated.", false);
            });
        }
        "open-fonts-modal" => {
            let target = id.to_owned();
            change(|app| {
                let (raw_list, os) = if target == "drawer" {
                    let p = app
                        .profiles
                        .iter()
                        .find(|p| s(p, "id") == app.drawer_profile);
                    (
                        p.map(|p| s(p, "fontList").to_owned()).unwrap_or_default(),
                        p.map(|p| s(p, "os").to_owned())
                            .unwrap_or_else(|| "Windows".into()),
                    )
                } else if let Some(ed) = app.editor.as_ref() {
                    (
                        s(&ed.draft, "fontList").to_owned(),
                        s(&ed.draft, "os").to_owned(),
                    )
                } else {
                    (String::new(), "Windows".into())
                };
                let selected: Vec<String> = if raw_list.trim().is_empty() {
                    font_hints(&os).iter().map(|s| (*s).to_owned()).collect()
                } else {
                    raw_list
                        .lines()
                        .map(str::trim)
                        .filter(|l| !l.is_empty())
                        .map(str::to_owned)
                        .collect()
                };
                app.form = json!({
                    "fontTarget": target,
                    "fontOs": os,
                    "fontSelected": selected,
                    "fontQuery": "",
                });
                app.modal = "fonts".into();
            });
        }
        "font-toggle" => {
            let name = id.to_owned();
            change(|app| {
                let mut list = read_str_vec(&app.form["fontSelected"]);
                if let Some(pos) = list.iter().position(|f| f == &name) {
                    list.remove(pos);
                } else {
                    list.push(name);
                }
                app.form["fontSelected"] = json!(list);
            });
        }
        "font-select-all" => change(|app| {
            app.form["fontSelected"] = json!(catalogs::fonts());
        }),
        "font-reset" => change(|app| {
            let os = s(&app.form, "fontOs").to_owned();
            app.form["fontSelected"] = json!(font_hints(&os));
        }),
        "font-save" => {
            let target = s(&a.form, "fontTarget").to_owned();
            let list = read_str_vec(&a.form["fontSelected"]);
            let joined = list.join("\n");
            if target == "drawer" {
                let pid = a.drawer_profile.clone();
                if let Some(mut profile) = a.profiles.iter().find(|p| s(p, "id") == pid).cloned() {
                    profile["fontList"] = json!(joined);
                    profile["fonts"] = json!("Masked");
                    if a.live() {
                        let _ =
                            request("PUT", &format!("/api/profiles/{pid}"), Some(profile)).await?;
                        refresh().await?;
                    } else {
                        change(|app| {
                            if let Some(slot) = app.profiles.iter_mut().find(|p| s(p, "id") == pid)
                            {
                                *slot = profile;
                            }
                        });
                    }
                }
            } else {
                change(|app| {
                    if let Some(ed) = app.editor.as_mut()
                        && ed.editable()
                    {
                        ed.set(&["fontList".into()], json!(joined));
                        ed.set(&["fonts".into()], json!("Masked"));
                    }
                });
            }
            change(|app| {
                app.modal.clear();
                app.say("Fonts updated.", false);
            });
        }
        "open-columns-modal" => change(|app| {
            app.columns_open = false;
            app.modal = "columns".into();
        }),
        "reset-columns" => change(|app| {
            app.profile_columns.clear();
            if let Ok(Some(st)) = window().local_storage() {
                let _ = st.remove_item("numera.profileColumns");
            }
        }),
        "open-add-custom-proxy" => change(|app| {
            app.form = json!({
                "cpType": "HTTP",
                "cpName": "",
                "cpHostPort": "",
                "cpUser": "",
                "cpPass": "",
                "cpChangeIp": "",
            });
            app.modal = "add-custom-proxy".into();
        }),
        "open-import-proxies" => change(|app| {
            app.form = json!({"text": ""});
            app.modal = "import-proxies".into();
        }),
        "custom-proxy-type" => {
            let ptype = id.to_owned();
            change(|app| app.form["cpType"] = json!(ptype));
        }
        "custom-proxy-save" => {
            let ptype = s(&a.form, "cpType").to_ascii_lowercase();
            let host_port = s(&a.form, "cpHostPort").trim().to_owned();
            let user = s(&a.form, "cpUser").trim().to_owned();
            let pass = s(&a.form, "cpPass").trim().to_owned();
            let name = s(&a.form, "cpName").trim().to_owned();
            let change_ip = s(&a.form, "cpChangeIp").trim().to_owned();
            let mut line = if !user.is_empty() || !pass.is_empty() {
                format!("{ptype}://{user}:{pass}@{host_port}")
            } else {
                format!("{ptype}://{host_port}")
            };
            if !change_ip.is_empty() {
                line.push_str(&format!(" [{change_ip}]"));
            }
            if !name.is_empty() {
                line.push_str(&format!(":{name}"));
            }
            if a.live() {
                let _ = request("POST", "/api/proxies", Some(json!({"text": line}))).await?;
                let pool = request("GET", "/api/proxies", None).await?;
                change(|app| {
                    app.pool = pool.as_array().cloned().unwrap_or_default();
                    app.modal.clear();
                    app.say("Proxy added.", false);
                });
            } else {
                change(|app| {
                    app.modal.clear();
                    app.say("Proxy added (preview).", false);
                });
            }
        }
        "pin-profile" => {
            let pid = id.to_owned();
            let mut pins = load_pinned();
            let pinned = if let Some(pos) = pins.iter().position(|x| x == &pid) {
                pins.remove(pos);
                false
            } else {
                pins.insert(0, pid.clone());
                true
            };
            save_pinned(&pins);
            change(|app| {
                app.row_menu_profile.clear();
                app.profiles.sort_by_key(|p| {
                    let id = s(p, "id");
                    pins.iter().position(|x| x == id).unwrap_or(usize::MAX)
                });
                app.say(
                    if pinned {
                        "Profile pinned."
                    } else {
                        "Profile unpinned."
                    },
                    false,
                );
            });
        }
        "open-bulk-modal" => {
            let kind = id.to_owned();
            change(|app| {
                app.form = json!({"folder": "", "tags": "", "extensions": "", "bookmarks": "", "prefix": "profile "});
                app.modal = kind;
            });
        }
        "bulk-apply" => {
            let field = id.to_owned();
            let ids: Vec<String> = a.selected.iter().cloned().collect();
            let val = s(&a.form, &field).to_owned();
            let mut updated = 0usize;
            for (idx, pid) in ids.iter().enumerate() {
                let Some(mut profile) = a.profiles.iter().find(|p| s(p, "id") == pid).cloned()
                else {
                    continue;
                };
                match field.as_str() {
                    "folder" => profile["folder"] = json!(val.trim()),
                    "tags" => {
                        let tags: Vec<String> = val
                            .split(',')
                            .map(str::trim)
                            .filter(|t| !t.is_empty())
                            .map(str::to_owned)
                            .collect();
                        profile["tags"] = json!(tags);
                    }
                    "extensions" => profile["extensions"] = json!(val),
                    "bookmarks" => profile["bookmarks"] = json!(val),
                    "prefix" => profile["name"] = json!(format!("{}{}", val.trim(), idx + 1)),
                    _ => {}
                }
                if a.live() {
                    let _ = request("PUT", &format!("/api/profiles/{pid}"), Some(profile)).await?;
                } else {
                    change(|app| {
                        if let Some(slot) = app.profiles.iter_mut().find(|p| s(p, "id") == pid) {
                            *slot = profile.clone();
                        }
                    });
                }
                updated += 1;
            }
            if a.live() && updated > 0 {
                refresh().await?;
            }
            change(|app| {
                app.modal.clear();
                app.say(format!("Updated {updated} profiles."), false);
            });
        }
        "default-os-pill" => {
            let next = id.to_owned();
            change(|app| {
                app.form["defOsPreset"] = json!(next);
            });
        }
        "save-default-settings" => {
            let payload = json!({
                "osPreset": s(&a.form, "defOsPreset"),
                "browserVersion": s(&a.form, "defBrowserVersion"),
                "screen": s(&a.form, "defScreen"),
                "minScreen": s(&a.form, "defMinScreen"),
                "maxScreen": s(&a.form, "defMaxScreen"),
                "nameTemplate": s(&a.form, "defNameTemplate"),
                "language": s(&a.form, "defLanguage"),
                "startUrlMode": s(&a.form, "defStartUrlMode"),
                "dns": s(&a.form, "defDns"),
                "launchArgs": s(&a.form, "defLaunchArgs"),
                "bookmarks": s(&a.form, "defBookmarks"),
                "disableImages": a.form["defDisableImages"] == true,
                "disableVideoAutoplay": a.form["defDisableVideoAutoplay"] == true,
            });
            if let Ok(Some(st)) = window().local_storage() {
                let _ = st.set_item("numera.defaultProfileSettings", &payload.to_string());
            }
            change(|app| app.say("Default profile settings saved.", false));
        }
        "reset-default-settings" => {
            if let Ok(Some(st)) = window().local_storage() {
                let _ = st.remove_item("numera.defaultProfileSettings");
            }
            change(|app| {
                app.form["defOsPreset"] = json!("win11");
                app.form["defBrowserVersion"] = json!("158.0.0.0");
                app.form["defScreen"] = json!("1920x1080");
                app.form["defMinScreen"] = json!("1280x720");
                app.form["defMaxScreen"] = json!("3840x2160");
                app.form["defNameTemplate"] = json!("profile {number from 1}");
                app.form["defLanguage"] = json!("Auto");
                app.form["defStartUrlMode"] = json!("previous");
                app.form["defDns"] = json!("");
                app.form["defLaunchArgs"] = json!("");
                app.form["defBookmarks"] = json!("");
                app.form["defDisableImages"] = json!(false);
                app.form["defDisableVideoAutoplay"] = json!(false);
                app.say("Default profile settings restored.", false);
            });
        }
        "toggle-default-flag" => {
            let key = id.to_owned();
            change(|app| {
                let cur = app.form[&key] == true;
                app.form[&key] = json!(!cur);
            });
        }
        _ => return Ok(false),
    }
    Ok(true)
}

pub fn load_default_profile_settings() -> Option<Value> {
    let st = window().local_storage().ok()??;
    let raw = st.get_item("numera.defaultProfileSettings").ok()??;
    serde_json::from_str::<Value>(&raw).ok()
}

pub fn hydrate_default_settings_form(app: &mut App) {
    let Some(saved) = load_default_profile_settings() else {
        return;
    };
    for (src, dst) in [
        ("osPreset", "defOsPreset"),
        ("browserVersion", "defBrowserVersion"),
        ("screen", "defScreen"),
        ("minScreen", "defMinScreen"),
        ("maxScreen", "defMaxScreen"),
        ("nameTemplate", "defNameTemplate"),
        ("language", "defLanguage"),
        ("startUrlMode", "defStartUrlMode"),
        ("dns", "defDns"),
        ("launchArgs", "defLaunchArgs"),
        ("bookmarks", "defBookmarks"),
    ] {
        if let Some(val) = saved.get(src).and_then(Value::as_str)
            && !val.is_empty()
        {
            app.form[dst] = json!(val);
        }
    }
    if let Some(b) = saved.get("disableImages").and_then(Value::as_bool) {
        app.form["defDisableImages"] = json!(b);
    }
    if let Some(b) = saved.get("disableVideoAutoplay").and_then(Value::as_bool) {
        app.form["defDisableVideoAutoplay"] = json!(b);
    }
}

pub fn apply_default_profile_settings(p: &mut Value) {
    let Some(saved) = load_default_profile_settings() else {
        return;
    };
    if let Some(preset) = saved.get("osPreset").and_then(Value::as_str)
        && !preset.is_empty()
        && preset != "auto"
    {
        let mapped = OS_PRESETS
            .iter()
            .find(|(id, _, _)| *id == preset)
            .map(|(_, _, base)| *base)
            .unwrap_or("Windows");
        p["osPreset"] = json!(preset);
        change_os(p, mapped);
    }
    if let Some(lang) = saved.get("language").and_then(Value::as_str)
        && !lang.trim().is_empty()
        && !lang.trim().eq_ignore_ascii_case("auto")
    {
        p["locale"] = json!(lang.trim());
        let mut ip = strings(&p["ipBased"]);
        ip.retain(|k| k != "languages");
        p["ipBased"] = json!(ip);
    }
    if let Some(tpl) = saved.get("nameTemplate").and_then(Value::as_str)
        && !tpl.trim().is_empty()
    {
        let cur = s(p, "name");
        if cur.is_empty() || cur.starts_with("Profile ") || cur.starts_with("profile ") {
            p["name"] = json!(tpl.replace("{number from 1}", "1"));
        }
    }
    if let Some(ver) = saved.get("browserVersion").and_then(Value::as_str)
        && !ver.is_empty()
    {
        p["browserVersion"] = json!(ver);
    }
    if let Some(scr) = saved.get("screen").and_then(Value::as_str)
        && !scr.is_empty()
    {
        p["screen"] = json!(scr);
    }
    if let Some(mode) = saved.get("startUrlMode").and_then(Value::as_str)
        && !mode.is_empty()
    {
        p["startUrlMode"] = json!(mode);
    }
    if let Some(dns) = saved.get("dns").and_then(Value::as_str)
        && !dns.is_empty()
    {
        p["dns"] = json!(dns);
    }
    if let Some(args) = saved.get("launchArgs").and_then(Value::as_str)
        && !args.is_empty()
    {
        p["launchArgs"] = json!(args);
    }
    if let Some(bm) = saved.get("bookmarks").and_then(Value::as_str)
        && !bm.is_empty()
    {
        p["bookmarks"] = json!(bm);
    }
    let mut push_off = |flag: &str| {
        if !p["switchedOff"].is_array() {
            p["switchedOff"] = json!([]);
        }
        if let Some(arr) = p["switchedOff"].as_array_mut()
            && !arr.iter().any(|v| v.as_str() == Some(flag))
        {
            arr.push(json!(flag));
        }
    };
    if saved["disableImages"] == true {
        push_off("disableImageLoading");
    }
    if saved["disableVideoAutoplay"] == true {
        push_off("disableVideoAutoplay");
    }
}
