use super::*;

pub(super) async fn dispatch(act: &str, id: &str, a: &App) -> Result<bool, ApiError> {
    match act {
        "regen-fingerprint" => change(|a| {
            if let Some(ed) = a.editor.as_mut()
                && ed.editable()
            {
                regenerate_fingerprint(&mut ed.draft);
                ed.message = "Generated a fresh fingerprint.".into();
            }
        }),
        "clear-proxy" => change(|a| {
            if let Some(ed) = a.editor.as_mut()
                && ed.editable()
            {
                ed.draft["proxy"] =
                    json!({"type":"HTTP","host":"","port":"","user":"","pass":"","country":"US"});
                ed.draft["_passwordSet"] = json!(true);
            }
        }),
        "toggle-pass-vis" => change(|a| {
            a.show_proxy_pass = !a.show_proxy_pass;
        }),
        "copy-ua" => {
            if let Some(ed) = a.editor.as_ref() {
                let ua = s(&ed.draft, "userAgent").to_owned();
                let _ = window().navigator().clipboard().write_text(&ua);
                change(|a| a.say("User-Agent copied.", false));
            }
        }
        "toggle-ext-editor" => change(|a| {
            if let Some(ed) = a.editor.as_mut()
                && ed.editable()
            {
                let open = ed.draft["_extEditOpen"] == true;
                ed.draft["_extEditOpen"] = json!(!open);
            }
        }),
        "remove-ext-line" => {
            if let Ok(idx) = id.parse::<usize>() {
                change(|a| {
                    if let Some(ed) = a.editor.as_mut()
                        && ed.editable()
                    {
                        let lines: Vec<String> = s(&ed.draft, "extensions")
                            .lines()
                            .map(str::trim)
                            .filter(|l| !l.is_empty())
                            .enumerate()
                            .filter(|(i, _)| *i != idx)
                            .map(|(_, l)| l.to_owned())
                            .collect();
                        ed.set(&["extensions".into()], json!(lines.join("\n")));
                    }
                });
            }
        }
        "toggle-fonts-mask" => change(|a| {
            if let Some(ed) = a.editor.as_mut()
                && ed.editable()
            {
                let next = if s(&ed.draft, "fonts").eq_ignore_ascii_case("real") {
                    "Masked"
                } else {
                    "Real"
                };
                ed.set(&["fonts".into()], json!(next));
            }
        }),
        "toggle-fonts-edit" => change(|a| {
            if let Some(ed) = a.editor.as_mut()
                && ed.editable()
            {
                let open = ed.draft["_fontsEditOpen"] == true;
                ed.draft["_fontsEditOpen"] = json!(!open);
            }
        }),
        "toggle-media-mask" => change(|a| {
            if let Some(ed) = a.editor.as_mut()
                && ed.editable()
            {
                let is_real = s(&ed.draft, "mediaDevices").eq_ignore_ascii_case("real");
                if is_real {
                    ed.set(&["mediaDevices".into()], json!("Masked"));
                    if ed.draft["mediaVideo"].as_u64().unwrap_or(0) == 0 {
                        ed.draft["mediaVideo"] = json!(1);
                    }
                    if ed.draft["mediaAudio"].as_u64().unwrap_or(0) == 0 {
                        ed.draft["mediaAudio"] = json!(1);
                    }
                    if ed.draft["mediaSpeakers"].as_u64().unwrap_or(0) == 0 {
                        ed.draft["mediaSpeakers"] = json!(1);
                    }
                } else {
                    ed.set(&["mediaDevices".into()], json!("Real"));
                }
            }
        }),
        "webgl-meta" => change(|a| {
            if let Some(ed) = a.editor.as_mut()
                && ed.editable()
            {
                if id.eq_ignore_ascii_case("real") {
                    ed.draft["_webglMetaMode"] = json!("Real");
                    ed.set(&["webglVendor".into()], json!(""));
                    ed.set(&["webglRenderer".into()], json!(""));
                } else {
                    ed.draft["_webglMetaMode"] = json!("Mask");
                    let os = if s(&ed.draft, "os").is_empty() {
                        "Windows"
                    } else {
                        s(&ed.draft, "os")
                    };
                    let gs = gpus(os);
                    if s(&ed.draft, "webglRenderer").is_empty() && !gs.is_empty() {
                        ed.set(&["webglRenderer".into()], json!(gs[0]));
                        ed.set(&["webglVendor".into()], json!(vendor(gs[0])));
                    }
                }
            }
        }),
        "row-menu" => change(|a| {
            a.quick_proxy_profile.clear();
            a.row_menu_profile = if a.row_menu_profile == id {
                String::new()
            } else {
                id.into()
            };
        }),
        "quick-proxy" => change(|a| {
            a.row_menu_profile.clear();
            a.quick_proxy_profile = if a.quick_proxy_profile == id {
                String::new()
            } else {
                id.into()
            };
        }),
        "apply-quick-proxy" => {
            if let Some((pid, px_id)) = id.split_once('|') {
                let proxy_val = if px_id.is_empty() {
                    Value::Null
                } else if let Some(px) = a.pool.iter().find(|x| s(x, "id") == px_id) {
                    json!({
                        "type": s(px, "type"),
                        "host": s(px, "host"),
                        "port": text(&px["port"]),
                        "user": s(px, "user"),
                        "pass": s(px, "pass"),
                        "country": s(px, "country"),
                    })
                } else {
                    return Ok(true);
                };
                if let Some(p) = a.profiles.iter().find(|p| s(p, "id") == pid) {
                    let mut patch = p.clone();
                    patch["proxy"] = proxy_val.clone();
                    patch["_passwordSet"] = json!(true);
                    if a.live() {
                        match request(
                            "PUT",
                            &format!("/api/profiles/{pid}"),
                            Some(for_write(&patch)),
                        )
                        .await
                        {
                            Ok(saved) => change(|a| {
                                a.quick_proxy_profile.clear();
                                if let Some(dst) = a.profiles.iter_mut().find(|p| s(p, "id") == pid)
                                {
                                    *dst = saved;
                                }
                                a.say("Proxy updated.", false);
                            }),
                            Err(err) => change(|a| a.say(err.message, true)),
                        }
                    } else {
                        change(|a| {
                            a.quick_proxy_profile.clear();
                            if let Some(dst) = a.profiles.iter_mut().find(|p| s(p, "id") == pid) {
                                dst["proxy"] = proxy_val;
                            }
                        });
                    }
                }
            }
        }
        "edit-note" => change(|a| {
            let note = a
                .profiles
                .iter()
                .find(|p| s(p, "id") == id)
                .map(|p| text(&p["notes"]))
                .unwrap_or_default();
            a.editing_note_profile = id.into();
            a.form["inlineNote"] = json!(note);
        }),
        "commit-note" => {
            let note = s(&a.form, "inlineNote").to_owned();
            if let Some(p) = a.profiles.iter().find(|p| s(p, "id") == id) {
                let mut patch = p.clone();
                patch["notes"] = json!(note);
                if a.live() {
                    match request(
                        "PUT",
                        &format!("/api/profiles/{id}"),
                        Some(for_write(&patch)),
                    )
                    .await
                    {
                        Ok(saved) => change(|a| {
                            if let Some(dst) = a.profiles.iter_mut().find(|p| s(p, "id") == id) {
                                *dst = saved;
                            }
                        }),
                        Err(err) => change(|a| a.say(err.message, true)),
                    }
                } else {
                    change(|a| {
                        if let Some(dst) = a.profiles.iter_mut().find(|p| s(p, "id") == id) {
                            dst["notes"] = json!(note);
                        }
                    });
                }
            }
            change(|a| a.editing_note_profile.clear());
        }
        "drawer-section" => change(|a| {
            if !a.drawer_sections.remove(id) {
                a.drawer_sections.insert(id.into());
            }
        }),
        "drawer-regen-fingerprint" => {
            if let Some(p) = a.profiles.iter().find(|p| s(p, "id") == id) {
                let mut next = p.clone();
                regenerate_fingerprint(&mut next);
                if a.live() {
                    match request(
                        "PUT",
                        &format!("/api/profiles/{id}"),
                        Some(for_write(&next)),
                    )
                    .await
                    {
                        Ok(saved) => change(|a| {
                            if let Some(dst) = a.profiles.iter_mut().find(|p| s(p, "id") == id) {
                                *dst = saved;
                            }
                            a.say("Fingerprint refreshed.", false);
                        }),
                        Err(err) => change(|a| a.say(err.message, true)),
                    }
                } else {
                    change(|a| {
                        if let Some(dst) = a.profiles.iter_mut().find(|p| s(p, "id") == id) {
                            *dst = next;
                        }
                        a.say("Fingerprint refreshed.", false);
                    });
                }
            }
        }
        "open-tab-for-profile" => {
            if let Some((pid, tab)) = id.split_once('|') {
                change(|a| {
                    a.row_menu_profile.clear();
                    a.drawer_profile.clear();
                });
                if let Some(p) = a.profiles.iter().find(|p| s(p, "id") == pid) {
                    open_editor(p.clone()).await;
                    change(|a| {
                        if let Some(ed) = a.editor.as_mut() {
                            ed.tab = normalize_tab(tab).into();
                        }
                    });
                }
            }
        }
        "copy-profile-id" => {
            let _ = window().navigator().clipboard().write_text(id);
            change(|a| {
                a.row_menu_profile.clear();
                a.say("Profile ID copied.", false);
            });
        }
        "set-theme-pref" => {
            let pref = match id {
                "light" | "dark" => id,
                _ => "system",
            };
            let resolved = if pref == "system" {
                if window()
                    .match_media("(prefers-color-scheme: dark)")
                    .ok()
                    .flatten()
                    .is_some_and(|mq| mq.matches())
                {
                    "dark"
                } else {
                    "light"
                }
            } else {
                pref
            };
            if let Ok(Some(storage)) = window().local_storage() {
                if pref == "system" {
                    let _ = storage.remove_item("ps-theme");
                } else {
                    let _ = storage.set_item("ps-theme", pref);
                }
            }
            change(|app| {
                app.theme_pref = pref.into();
                app.theme = resolved.into();
            });
            sync_native_theme();
        }
        _ => return Ok(false),
    }
    Ok(true)
}
