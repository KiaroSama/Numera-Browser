use super::*;

fn parse_single_proxy_input(raw: &str) -> Option<Value> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let (scheme, rest) = if let Some((s, r)) = trimmed.split_once("://") {
        let upper = match s.to_ascii_lowercase().as_str() {
            "socks5" | "socks5h" => "SOCKS5",
            "https" => "HTTPS",
            _ => "HTTP",
        };
        (upper, r)
    } else {
        ("HTTP", trimmed)
    };
    let (host, port, user, pass) = if let Some((auth, addr)) = rest.rsplit_once('@') {
        let (h, p) = addr.rsplit_once(':')?;
        let (u, pw) = auth.split_once(':').unwrap_or((auth, ""));
        (h.trim(), p.trim(), u.trim(), pw.trim())
    } else {
        let parts: Vec<&str> = rest.split(':').collect();
        match parts.as_slice() {
            [h, p] => (h.trim(), p.trim(), "", ""),
            [h, p, u, pw] => (h.trim(), p.trim(), u.trim(), pw.trim()),
            _ => return None,
        }
    };
    if host.is_empty() || port.parse::<u16>().is_err() {
        return None;
    }
    Some(json!({
        "type": scheme,
        "host": host,
        "port": port,
        "user": user,
        "pass": pass,
        "country": "US"
    }))
}

pub(super) async fn dispatch(act: &str, id: &str, a: &App) -> Result<bool, ApiError> {
    match act {
        "nav" => {
            release_icons();
            change(|a| {
                a.view = id.into();
                if id == "settings" {
                    a.settings_tab = "overview".into();
                } else {
                    a.settings_tab.clear();
                }
                a.view_error = None;
                a.modal.clear();
                a.audit_target.clear();
                a.drawer_profile.clear();
                a.add_menu_open = false;
                a.rename.clear();
            });
            draw();
            load_visible_view(false).await;
        }
        "nav-api" => {
            release_icons();
            change(|a| {
                a.view = "settings".into();
                a.settings_tab = "api".into();
                a.view_error = None;
                a.modal.clear();
                a.audit_target.clear();
                a.drawer_profile.clear();
                a.add_menu_open = false;
                a.rename.clear();
            });
            draw();
            load_visible_view(false).await;
        }
        "nav-default-profile" => {
            release_icons();
            change(|a| {
                a.view = "settings".into();
                a.settings_tab = "default-profile".into();
                a.view_error = None;
                a.modal.clear();
                a.audit_target.clear();
                a.drawer_profile.clear();
                a.add_menu_open = false;
                a.rename.clear();
            });
            draw();
            load_visible_view(false).await;
        }
        "settings-tab" => {
            if matches!(
                id,
                "overview" | "default-profile" | "updates" | "api" | "storage" | "about"
            ) {
                change(|a| {
                    a.settings_tab = id.into();
                });
            }
        }
        "profile-tab" => {
            let tab = if id == "trash" { "trash" } else { "active" };
            change(|a| {
                a.view = "profiles".into();
                a.profile_tab = tab.into();
                a.trash_error.clear();
                a.selected.clear();
            });
            draw();
            if tab == "trash" && a.live() {
                change(|a| a.trash_loading = true);
                draw();
                load_trash().await;
            }
        }
        "refresh-trash" => {
            if a.live() {
                load_trash().await;
            }
        }
        "audit-profile" => {
            let target_id = if !id.is_empty() {
                id.to_owned()
            } else {
                a.audit_target.clone()
            };
            if target_id.is_empty() {
                return Ok(true);
            }
            if a.live() {
                let path = crate::release_controls::profile_path(&target_id, "/audit")
                    .ok_or_else(|| fail("Invalid profile ID."))?;
                let report = request("POST", &path, None).await?;
                if alive() {
                    change(|a| {
                        a.audits.insert(target_id.clone(), report);
                        a.audit_target = target_id;
                    });
                }
            } else if let Some(p) = a.profiles.iter().find(|p| s(p, "id") == target_id) {
                let report = local_audit(p);
                change(|a| {
                    a.audits.insert(target_id.clone(), report);
                    a.audit_target = target_id;
                });
            }
        }
        "close-audit" => {
            change(|a| a.audit_target.clear());
            restore_last_focus();
        }
        "noop" => {}
        "restore-profile" => {
            if a.live() {
                let path = crate::release_controls::profile_path(id, "/restore")
                    .ok_or_else(|| fail("Invalid profile ID."))?;
                request("POST", &path, None).await?;
                change(|a| a.say("Profile restored.", false));
                let _ = refresh().await;
                load_trash().await;
            } else {
                change(|a| {
                    if let Some(pos) = a
                        .trash
                        .iter()
                        .position(|t| s(t, "profile_id") == id || s(t, "id") == id)
                    {
                        let entry = a.trash.remove(pos);
                        let restored = entry.get("profile").cloned().unwrap_or_else(|| {
                            let mut p = new_profile("", a.default_engine());
                            p["id"] = json!(id);
                            p["name"] = entry["name"].clone();
                            p["_new"] = json!(false);
                            p
                        });
                        a.profiles.push(restored);
                        a.say("Profile restored.", false);
                    }
                });
            }
        }
        "purge-profile" => confirm(
            "purge-profile",
            vec![id.into()],
            "Delete permanently?",
            "This permanently removes the profile and its saved data. You cannot undo this.",
            "Delete permanently",
        ),
        "empty-trash" => confirm(
            "empty-trash",
            vec![],
            "Empty trash?",
            "This permanently removes every profile in Trash. You cannot undo this.",
            "Empty trash",
        ),
        "retry-view" => load_visible_view(true).await,
        "folder" => change(|a| {
            a.folder = id.into();
            a.view = "profiles".into();
            a.view_error = None;
            a.page = 0;
            a.modal.clear();
        }),
        "theme" => {
            theme_sweep::stop(true);
            let from_dark = snapshot().theme != "light";
            let next = if from_dark { "light" } else { "dark" };
            if let Ok(Some(storage)) = window().local_storage() {
                let _ = storage.set_item("ps-theme", next);
            }
            theme_sweep::play(
                &window(),
                &document(),
                from_dark,
                move || {
                    change(|app| {
                        app.theme_pref = next.into();
                        app.theme = next.into();
                    });
                    draw();
                },
                sync_native_theme,
            );
        }
        "toggle-sidebar" => change(|a| {
            a.sidebar_collapsed = !a.sidebar_collapsed;
        }),
        "drawer" => change(|a| {
            if a.drawer_profile == id {
                a.drawer_profile.clear();
            } else {
                a.drawer_profile = id.into();
                if let Some(obj) = a.form.as_object_mut() {
                    for key in [
                        "drawerEdit",
                        "drawerName",
                        "drawerNote",
                        "drawerFolder",
                        "drawerScreen",
                        "drawerTimezone",
                        "drawerLaunchArgs",
                        "drawerBookmarks",
                    ] {
                        obj.remove(key);
                    }
                }
            }
        }),
        "close-drawer" => change(|a| a.drawer_profile.clear()),
        "add-menu" => change(|a| a.add_menu_open = !a.add_menu_open),
        "window-min" => {
            let _ = post_bridge_json("/window", json!({"action": "minimize"})).await;
        }
        "window-max" => {
            let _ = post_bridge_json("/window", json!({"action": "toggle-maximize"})).await;
        }
        "window-close" => {
            let _ = post_bridge_json("/window", json!({"action": "close"})).await;
        }
        "quick-new" => {
            change(|a| a.add_menu_open = false);
            let mut p = new_profile(&a.folder, a.default_engine());
            super::gologin_modals::apply_default_profile_settings(&mut p);
            let id = local_id();
            let short = &id[..id.len().min(6)];
            p["id"] = json!(id);
            p["name"] = json!(format!("Profile {short}"));
            open_editor(p).await;
        }
        "paste-proxy" => {
            let clip = window().navigator().clipboard();
            if let Ok(text_js) = JsFuture::from(clip.read_text()).await
                && let Some(raw) = text_js.as_string()
                && let Some(parsed) = parse_single_proxy_input(&raw)
            {
                change(|a| {
                    if let Some(ed) = a.editor.as_mut()
                        && ed.editable()
                    {
                        ed.draft["proxy"] = parsed;
                        ed.draft["_passwordSet"] = json!(true);
                        a.say("Proxy pasted into this profile.", false);
                    }
                });
            } else {
                change(|a| {
                    a.say("Copy a proxy string first (host:port:user:pass or protocol://user:pass@host:port).", true)
                });
            }
        }
        "new" => {
            change(|a| a.add_menu_open = false);
            let mut p = new_profile(&a.folder, a.default_engine());
            super::gologin_modals::apply_default_profile_settings(&mut p);
            p["id"] = json!(local_id());
            p["name"] = json!(next_profile_name(&a.profiles));
            open_editor(p).await;
        }
        "edit" => {
            change(|a| {
                a.drawer_profile.clear();
                a.row_menu_profile.clear();
                a.quick_proxy_profile.clear();
            });
            if let Some(p) = a.profiles.iter().find(|p| s(p, "id") == id) {
                open_editor(p.clone()).await;
            }
        }
        "close-editor" => {
            if a.editor.as_ref().is_none_or(|e| !e.saving) {
                change(|a| a.editor = None);
            }
        }
        "save" => save().await?,
        "tab" => change(|a| {
            if let Some(ed) = a.editor.as_mut()
                && ed.editable()
            {
                ed.tab = normalize_tab(id).into();
            }
        }),
        "resolve-mine" | "resolve-latest" => change(|a| {
            if let Some(ed) = a.editor.as_mut() {
                ed.resolve(id.parse().unwrap_or(0), act == "resolve-latest");
            }
        }),
        "toggle-proxy" => change(|a| {
            if let Some(ed) = a.editor.as_mut()
                && ed.editable()
            {
                if ed.draft["proxy"].is_object() {
                    ed.draft["proxy"] = Value::Null;
                } else {
                    ed.draft["proxy"] = json!({"type":"HTTP","host":"","port":"","user":"","pass":"","country":"US"});
                    ed.draft["_passwordSet"] = json!(true);
                }
            }
        }),
        "dnt" => change(|a| {
            if let Some(ed) = a.editor.as_mut() {
                let next = ed.draft["dnt"] != true;
                ed.set(&["dnt".into()], json!(next));
            }
        }),
        "pick" => {
            let parts = id.splitn(3, '|').collect::<Vec<_>>();
            if parts.len() == 3 {
                edit(parts[0], parts[1], parts[2]).map_err(fail)?;
            }
        }
        "ip" | "timezone-auto" | "timezone-manual" => change(|a| {
            if let Some(ed) = a.editor.as_mut() {
                if !ed.editable() {
                    return;
                }
                let signal = if act == "ip" { id } else { "timezone" };
                let mut v = strings(&ed.draft["ipBased"]);
                let on = v.contains(&signal.to_owned());
                if act == "timezone-manual" || on && act == "ip" {
                    v.retain(|v| v != signal);
                } else if !on {
                    v.push(signal.into());
                }
                ed.draft["ipBased"] = json!(v);
            }
        }),
        "keep" => {
            if let Some((key, value)) = id.split_once('|') {
                change(|a| {
                    if let Some(ed) = a.editor.as_mut() {
                        if !ed.editable() {
                            return;
                        }
                        let mut v = strings(&ed.draft[key]);
                        if v.contains(&value.into()) {
                            v.retain(|v| v != value);
                        } else {
                            v.push(value.into());
                        }
                        ed.draft[key] = json!(v);
                    }
                });
            }
        }
        "select" => change(|a| App::toggle_set(&mut a.selected, id.into())),
        "select-all" => change(App::toggle_all),
        "clear-selection" => change(|a| a.selected.clear()),
        "filters" => change(|a| {
            a.filter_open = !a.filter_open;
            if a.filter_open {
                a.columns_open = false;
                a.profiles_more_open = false;
            }
        }),
        "toggle-columns" => change(|a| {
            a.columns_open = !a.columns_open;
            if a.columns_open {
                a.filter_open = false;
                a.profiles_more_open = false;
            }
        }),
        "toggle-more-profiles" => change(|a| {
            a.profiles_more_open = !a.profiles_more_open;
            if a.profiles_more_open {
                a.filter_open = false;
                a.columns_open = false;
            }
        }),
        "toggle-column" => {
            if matches!(
                id,
                "environment"
                    | "engine"
                    | "audit"
                    | "lastActive"
                    | "proxyType"
                    | "proxyPort"
                    | "proxyUser"
                    | "tags"
                    | "folders"
                    | "os"
                    | "browserVersion"
                    | "lastUpdate"
                    | "created"
            ) {
                change(|a| {
                    if let Some(pos) = a.profile_columns.iter().position(|k| k == id) {
                        a.profile_columns.remove(pos);
                    } else {
                        a.profile_columns.push(id.into());
                    }
                    if let Ok(Some(storage)) = window().local_storage() {
                        let _ =
                            storage.set_item("numera.profileColumns", &a.profile_columns.join(","));
                    }
                });
            }
        }
        "focus-profile-search" => {
            if let Some(el) = document()
                .get_element_by_id("profile-search")
                .and_then(|el| el.dyn_into::<HtmlElement>().ok())
            {
                let _ = el.focus();
            }
        }
        "filter" => {
            if let Some((key, value)) = id.split_once('|') {
                change(|a| {
                    let v = if a.filters.get(key).is_some_and(|v| v == value) {
                        String::new()
                    } else {
                        value.into()
                    };
                    a.filters.insert(key.into(), v);
                    a.page = 0;
                });
            }
        }
        "clear-filters" | "clear-search" => change(|a| {
            a.filters.clear();
            a.query.clear();
            a.page = 0;
        }),
        "page" => change(|a| a.page = id.parse().unwrap_or(0)),
        "run" => {
            let running = a
                .profiles
                .iter()
                .find(|p| s(p, "id") == id)
                .is_some_and(|p| s(p, "status") == "running");
            if let Err(e) = profile_session(id, !running).await {
                change(|a| {
                    a.say(
                        format!("{} failed: {e}", if running { "Stop" } else { "Launch" }),
                        true,
                    )
                });
                let _ = refresh().await;
            }
        }
        "clone" => {
            if let Some(p) = a.profiles.iter().find(|p| s(p, "id") == id) {
                let mut copy = p.clone();
                copy.as_object_mut().map(|p| p.remove("id"));
                copy["name"] = json!(format!("{}-copy", text(&p["name"])));
                copy["status"] = json!("stopped");
                copy["lastActive"] = json!("never");
                copy["_new"] = json!(true);
                if a.live() {
                    request("POST", "/api/profiles", Some(without_marker(copy))).await?;
                    refresh().await?;
                } else {
                    copy["id"] = json!(local_id());
                    change(|a| a.profiles.push(copy));
                }
            }
        }
        "rename-profile" => change(|a| {
            a.rename = id.into();
            a.form["rename"] = a
                .profiles
                .iter()
                .find(|p| s(p, "id") == id)
                .map(|p| json!(text(&p["name"])))
                .unwrap_or(Value::Null);
        }),
        "commit-rename" => {
            if let Some(p) = a.profiles.iter().find(|p| s(p, "id") == a.rename) {
                let name = s(&a.form, "rename").trim();
                if !name.is_empty() && p["name"] != name {
                    let mut patch = p.clone();
                    patch["name"] = json!(name);
                    if a.live() {
                        match request(
                            "PUT",
                            &format!("/api/profiles/{}", a.rename),
                            Some(for_write(&patch)),
                        )
                        .await
                        {
                            Ok(saved) => change(|a| {
                                if let Some(p) =
                                    a.profiles.iter_mut().find(|p| s(p, "id") == a.rename)
                                {
                                    *p = saved;
                                }
                            }),
                            Err(err) => change(|a| a.say(err.message, true)),
                        }
                    } else {
                        change(|a| {
                            if let Some(p) = a.profiles.iter_mut().find(|p| s(p, "id") == a.rename)
                            {
                                p["name"] = json!(name);
                            }
                        });
                    }
                }
            }
            change(|a| a.rename.clear());
        }
        "bulk-launch" => bulk_sessions(false).await?,
        "bulk-warmup" => bulk_sessions(true).await?,
        "delete-profile" | "delete-selected" => {
            let rows = chosen_profiles(if act == "delete-profile" { id } else { "" });
            let n = rows.len();
            let running = rows.iter().filter(|p| s(p, "status") == "running").count();
            let (title, body, label) = if n == 1 {
                (
                    "Move this profile to Trash?".into(),
                    format!(
                        "This moves the profile to Trash so you can restore it later or delete it permanently. {running} running now."
                    ),
                    "Move to Trash",
                )
            } else {
                (
                    format!("Delete {n} profiles?"),
                    format!(
                        "This moves {n} profiles to Trash so you can restore them later or delete them permanently from Trash. {running} running now."
                    ),
                    "Move to Trash",
                )
            };
            confirm(
                "delete-profiles",
                rows.iter().map(|p| s(p, "id").into()).collect(),
                &title,
                &body,
                label,
            );
        }
        "export-profiles" => {
            let (file, msg) = export_profiles(&a.selected_profiles());
            download(
                &format!("numera-profiles-{}.json", a.selected_profiles().len()),
                &serde_json::to_string_pretty(&file)
                    .map_err(|e| fail(format!("Could not encode profiles: {e}")))?,
                "application/json",
            )?;
            change(|a| a.say(msg, false));
        }
        "import-profiles" => {
            change(|a| {
                a.add_menu_open = false;
                a.profiles_more_open = false;
            });
            if !a.live() {
                change(|a| {
                    a.say(
                        "Start the engine (Numera-Browser-cli serve) to import profiles.",
                        false,
                    )
                });
            } else {
                pick_file("profiles", ".json,application/json")?;
            }
        }
        "bulk" => change(|a| {
            a.profiles_more_open = false;
            a.add_menu_open = false;
            a.modal = "bulk".into();
            a.batch = Batch::default();
            a.batch.engine = a.default_engine().into();
        }),
        "sync" => change(|a| {
            a.modal = "sync".into();
            a.form = json!({});
        }),
        "batch-chip" => {
            if let Some((key, value)) = id.split_once('|') {
                change(|a| {
                    let v = match key {
                        "os" => &mut a.batch.os,
                        "countries" => &mut a.batch.countries,
                        _ => &mut a.batch.versions,
                    };
                    if v.contains(&value.into()) {
                        if v.len() > 1 {
                            v.retain(|v| v != value);
                        }
                    } else {
                        v.push(value.into());
                    }
                });
            }
        }
        "batch-randomize" => change(|a| a.batch.randomize = !a.batch.randomize),
        "create-batch" => {
            if a.busy {
                return Ok(true);
            }
            change(|a| {
                a.busy = true;
                a.batch_progress = 0;
            });
            draw();
            let mut profiles = a
                .batch
                .build(&a.folder, |n| (js_sys::Math::random() * n as f64) as usize);
            let result = async {
                if a.live() {
                    for (chunk_index, chunk) in profiles.chunks(500).enumerate() {
                        request(
                            "POST",
                            "/api/profiles/batch",
                            Some(json!({"profiles":chunk})),
                        )
                        .await?;
                        change(|a| {
                            a.batch_progress = ((chunk_index + 1) * 500).min(profiles.len())
                        });
                        draw();
                    }
                    refresh().await?;
                } else {
                    for p in &mut profiles {
                        p["id"] = json!(local_id());
                    }
                    change(|a| a.profiles.extend(profiles));
                }
                Ok::<_, ApiError>(())
            }
            .await;
            change(|a| {
                a.busy = false;
                if result.is_ok() {
                    a.modal.clear();
                }
            });
            result?;
        }
        "apply-sync" => {
            let patch = sync_patch(&a.form);
            if patch.as_object().is_none_or(|o| o.is_empty()) || a.busy {
                return Ok(true);
            }
            let ids = a
                .selected_profiles()
                .iter()
                .map(|p| s(p, "id").to_owned())
                .collect::<Vec<_>>();
            if a.live() {
                match request(
                    "POST",
                    "/api/profiles/bulk",
                    Some(json!({"ids":ids,"patch":patch})),
                )
                .await
                {
                    Ok(saved) => {
                        let done = list(&saved).len();
                        change(|a| {
                            a.say(
                                if done < ids.len() {
                                    format!(
                                        "Edited {done} of {}. {} no longer existed.",
                                        ids.len(),
                                        ids.len() - done
                                    )
                                } else {
                                    format!("Edited {done} profile(s).")
                                },
                                done < ids.len(),
                            )
                        });
                        let _ = refresh().await;
                        let _ = refresh_config().await;
                    }
                    Err(e) => {
                        let _ = refresh_config().await;
                        change(|a| a.say(format!("Bulk edit failed: {e}"), true));
                    }
                }
            } else {
                change(|a| {
                    for p in &mut a.profiles {
                        if ids.contains(&s(p, "id").to_owned()) {
                            merge_patch(p, &patch);
                        }
                    }
                    if !s(&patch, "engine").is_empty() {
                        a.config["default_engine"] = patch["engine"].clone();
                    }
                });
            }
            change(|a| {
                a.selected.clear();
                a.modal.clear();
            });
        }
        _ => return Ok(false),
    }
    Ok(true)
}
