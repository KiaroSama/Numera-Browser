use super::*;

#[wasm_bindgen]
pub fn start() -> Result<(), JsValue> {
    shutdown();
    let mut state = App::default();
    let origin = option_env!("NUMERA_API_URL")
        .map(str::to_owned)
        .or_else(|| window().location().origin().ok());
    state.mcp_bridge_command = origin
        .as_deref()
        .and_then(crate::release_controls::bridge_command);
    if let Ok(Some(storage)) = window().local_storage() {
        TOKEN.with(|t| {
            *t.borrow_mut() = storage
                .get_item("numera.token")
                .ok()
                .flatten()
                .unwrap_or_default()
        });
        state.theme_pref = storage
            .get_item("ps-theme")
            .ok()
            .flatten()
            .filter(|theme| theme == "light" || theme == "dark")
            .unwrap_or_else(|| "system".into());
        state.theme = if state.theme_pref == "system" {
            if window()
                .match_media("(prefers-color-scheme: dark)")
                .ok()
                .flatten()
                .is_some_and(|mq| mq.matches())
            {
                "dark".into()
            } else {
                "light".into()
            }
        } else {
            state.theme_pref.clone()
        };
        if let Ok(Some(raw)) = storage.get_item("numera.profileColumns") {
            state.profile_columns = raw
                .split(',')
                .filter(|k| matches!(*k, "environment" | "engine" | "audit" | "lastActive"))
                .map(str::to_owned)
                .collect();
        }
    }
    let bridge = Reflect::get(window().as_ref(), &JsValue::from_str("__NUMERA_UPDATES__"))
        .unwrap_or(JsValue::UNDEFINED);
    state.update_bridge = js_value(&bridge).and_then(|v| updates::bridge(&v));
    let r = Rc::new(RefCell::new(Runtime {
        state,
        listeners: vec![],
        timers: vec![],
        controllers: vec![],
        update_sequence: 0,
        update_controller: None,
        theme_syncing: false,
        timer_callbacks: vec![],
        startup_error: None,
        last_poll: js_sys::Date::now(),
        update_next: f64::INFINITY,
        last_focus: String::new(),
        last_markup: String::new(),
        last_theme: String::new(),
        disposed: false,
    }));
    RUNTIME.with(|global| *global.borrow_mut() = Some(r));
    let startup_error = Closure::wrap(Box::new(move |message: JsValue| {
        let message = message.as_string().unwrap_or_default();
        let location = window().location().href().unwrap_or_default();
        if alive() {
            change(|a| a.startup_failed(&message, &location));
            draw();
        }
    }) as Box<dyn FnMut(JsValue)>);
    Reflect::set(
        window().as_ref(),
        &JsValue::from_str("numeraError"),
        startup_error.as_ref(),
    )?;
    runtime().borrow_mut().startup_error = Some(startup_error);
    let root = document()
        .get_element_by_id("root")
        .ok_or_else(|| JsValue::from_str("Missing root"))?;
    listen(root.clone().into(), "mousedown", move |ev| {
        let Some(me) = ev.dyn_ref::<web_sys::MouseEvent>() else {
            return;
        };
        if me.button() != 0 {
            return;
        }
        let Some(target) = ev.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
            return;
        };
        if target
            .closest("button, a, input, select, textarea, kbd")
            .ok()
            .flatten()
            .is_some()
        {
            return;
        }
        if target
            .closest("[data-window-drag]")
            .ok()
            .flatten()
            .is_some()
        {
            ev.prevent_default();
            spawn_local(async move {
                let _ = post_bridge_json("/window", json!({"action": "start-dragging"})).await;
            });
        }
    });
    listen(root.clone().into(), "click", move |ev| {
        let Some(target) = ev
            .target()
            .and_then(|t| t.dyn_into::<Element>().ok())
            .and_then(|t| t.closest("[data-action]").ok().flatten())
        else {
            return;
        };
        if target.has_attribute("disabled") {
            return;
        }
        ev.prevent_default();
        let act = target.get_attribute("data-action").unwrap_or_default();
        let id = target.get_attribute("data-id").unwrap_or_default();
        if matches!(
            act.as_str(),
            "commands"
                | "audit-profile"
                | "edit"
                | "new"
                | "sync"
                | "bulk"
                | "edit-proxy"
                | "import-proxies"
                | "rename-folder"
                | "delete-profile"
                | "delete-selected"
                | "purge-profile"
                | "empty-trash"
        ) {
            let prev = target.id();
            runtime().borrow_mut().last_focus = prev;
        }
        spawn_local(async move {
            let outcome = handle(&act, &id).await;
            let theme_ok = act == "theme" && outcome.is_ok();
            if let Err(err) = outcome
                && alive()
            {
                change(|a| a.say(err.message, true));
            }
            if alive() && !theme_ok {
                draw();
            }
        });
    });
    for event in ["input", "change"] {
        listen(root.clone().into(), event, move |ev| {
            let Some(target) = ev.target().and_then(|t| t.dyn_into::<Element>().ok()) else {
                return;
            };
            let Some(scope) = target.get_attribute("data-scope") else {
                return;
            };
            let key = target.get_attribute("data-field").unwrap_or_default();
            let value = value_of(&target);
            let is_select = target.dyn_ref::<HtmlSelectElement>().is_some();
            if ev.type_() == "change" && !is_select {
                return;
            }
            if let Err(err) = edit(&scope, &key, &value) {
                change(|a| a.say(err, true));
            }
            if scope == "app" && key == "command" {
                let q = value.trim().to_owned();
                change(|a| {
                    a.command_index = 0;
                    if q.is_empty() {
                        a.search_results = None;
                        a.search_query_sent.clear();
                    }
                });
                if !q.is_empty() && snapshot().live() && snapshot().search_query_sent != q {
                    let encoded: String =
                        url::form_urlencoded::byte_serialize(q.as_bytes()).collect();
                    change(|a| a.search_query_sent = q.clone());
                    spawn_local(async move {
                        if let Ok(res) =
                            request("GET", &format!("/api/search?q={encoded}"), None).await
                            && alive()
                            && snapshot().command.trim() == q
                        {
                            change(|a| a.search_results = Some(res));
                            draw();
                        }
                    });
                }
            }
            draw();
        });
    }
    listen(root.into(), "focusout", move |ev| {
        let target = ev.target().and_then(|t| t.dyn_into::<Element>().ok());
        if target.is_some_and(|t| t.id() == "rename-profile") {
            spawn_local(async {
                let _ = handle("commit-rename", "").await;
                draw();
            });
        }
    });
    listen(document().into(), "keydown", move |ev| {
        let Ok(key) = ev.dyn_into::<KeyboardEvent>() else {
            return;
        };
        if (key.ctrl_key() || key.meta_key()) && key.key().eq_ignore_ascii_case("k") {
            key.prevent_default();
            let opening = snapshot().modal != "commands";
            if opening {
                let prev = document()
                    .active_element()
                    .map(|el| el.id())
                    .unwrap_or_default();
                runtime().borrow_mut().last_focus = prev;
            }
            change(|a| {
                a.modal = if opening {
                    "commands".into()
                } else {
                    String::new()
                };
                a.command.clear();
                a.command_index = 0;
                a.search_results = None;
                a.search_query_sent.clear();
            });
            draw();
            if !opening {
                restore_last_focus();
            }
        } else if key.key() == "Escape" {
            let snap = snapshot();
            let had_overlay = !snap.row_menu_profile.is_empty()
                || !snap.quick_proxy_profile.is_empty()
                || !snap.editing_note_profile.is_empty()
                || snap.columns_open
                || snap.profiles_more_open
                || snap.add_menu_open
                || !snap.drawer_profile.is_empty()
                || !snap.audit_target.is_empty()
                || !snap.modal.is_empty()
                || snap.editor.is_some()
                || !snap.update_approval.is_null();
            change(|a| {
                if !a.row_menu_profile.is_empty()
                    || !a.quick_proxy_profile.is_empty()
                    || !a.editing_note_profile.is_empty()
                    || a.columns_open
                    || a.profiles_more_open
                    || a.add_menu_open
                {
                    a.row_menu_profile.clear();
                    a.quick_proxy_profile.clear();
                    a.editing_note_profile.clear();
                    a.columns_open = false;
                    a.profiles_more_open = false;
                    a.add_menu_open = false;
                    return;
                }
                if !a.drawer_profile.is_empty() {
                    a.drawer_profile.clear();
                    return;
                }
                if !a.audit_target.is_empty() {
                    a.audit_target.clear();
                    return;
                }
                if !a.update_approval.is_null() {
                    a.update_approval = Value::Null;
                } else if a.modal == "commands" || !a.modal.is_empty() && !a.busy {
                    a.modal.clear();
                    a.search_results = None;
                    a.search_query_sent.clear();
                } else if a.editor.as_ref().is_some_and(|ed| !ed.saving) {
                    a.editor = None;
                    return;
                }
                if !a.rename.is_empty() {
                    a.rename.clear();
                }
            });
            draw();
            if had_overlay {
                restore_last_focus();
            }
        } else if snapshot().modal == "commands"
            && ["ArrowDown", "ArrowUp", "Home", "End", "Enter"].contains(&key.key().as_str())
        {
            let active_id = document()
                .active_element()
                .map(|e| e.id())
                .unwrap_or_default();
            if key.key() == "Enter" && active_id != "command-query" {
                return;
            }
            key.prevent_default();
            if key.key() == "Enter" {
                let i = snapshot().command_index;
                spawn_local(async move {
                    let _ = handle("command", &i.to_string()).await;
                    draw();
                });
            } else {
                let max_idx = snapshot().commands().len().saturating_sub(1);
                change(|a| {
                    a.command_index = match key.key().as_str() {
                        "ArrowDown" => (a.command_index + 1).min(max_idx),
                        "ArrowUp" => a.command_index.saturating_sub(1),
                        "Home" => 0,
                        _ => max_idx,
                    };
                });
                draw();
                let next_id = format!("cmd-opt-{}", snapshot().command_index);
                if let Some(opt) = document().get_element_by_id(&next_id) {
                    opt.scroll_into_view();
                }
            }
        } else if key.key() == "Enter" {
            let id = document()
                .active_element()
                .map(|e| e.id())
                .unwrap_or_default();
            let action = match id.as_str() {
                "rename-profile" => "commit-rename",
                "form-newFolder" => "create-folder",
                "form-extension" => "add-extension",
                "form-tokenName" => "create-token",
                "form-token" => "unlock",
                _ => "",
            };
            if !action.is_empty() {
                key.prevent_default();
                spawn_local(async move {
                    let _ = handle(action, "").await;
                    draw();
                });
            }
        } else if key.key() == "Tab"
            && (!snapshot().update_approval.is_null()
                || !snapshot().modal.is_empty()
                || snapshot().editor.is_some()
                || !snapshot().audit_target.is_empty())
        {
            trap_focus(&key);
        }
    });
    listen(window().into(), "numera-updates-ready", move |_| {
        if let Ok(v) = Reflect::get(window().as_ref(), &JsValue::from_str("__NUMERA_UPDATES__")) {
            change(|a| a.update_bridge = js_value(&v).and_then(|v| updates::bridge(&v)));
            sync_native_theme();
            spawn_local(async {
                let _ = run_update("status", "").await;
            });
        }
    });
    draw();
    sync_native_theme();
    spawn_local(async {
        connect(false).await;
    });
    let callback = Closure::wrap(Box::new(move || {
        if !alive() {
            return;
        }
        let (can_poll, poll_every, has_updates, expired) = {
            let r = runtime();
            let r = r.borrow();
            let a = &r.state;
            (
                a.can_poll(),
                a.poll_every(),
                a.update_bridge.is_some(),
                a.toasts.iter().any(|t| t.expires <= js_sys::Date::now()),
            )
        };
        runtime()
            .borrow_mut()
            .listeners
            .retain(|(target, event, callback)| {
                let detached = target
                    .dyn_ref::<web_sys::Node>()
                    .is_some_and(|n| !n.is_connected());
                if detached {
                    let _ = target.remove_event_listener_with_callback(
                        event,
                        callback.as_ref().unchecked_ref(),
                    );
                }
                !detached
            });
        if expired {
            change(|a| a.toasts.retain(|t| t.expires > js_sys::Date::now()));
            draw();
        }
        let elapsed = js_sys::Date::now() - runtime().borrow().last_poll;
        if !can_poll {
            runtime().borrow_mut().last_poll = js_sys::Date::now();
        }
        if can_poll && elapsed >= f64::from(poll_every) {
            runtime().borrow_mut().last_poll = js_sys::Date::now();
            spawn_local(async {
                let _ = refresh().await;
                if alive() && snapshot().view == "workflows" && !snapshot().busy {
                    parity::load_runs().await;
                }
                if alive() && snapshot().view == "engines" {
                    parity::load_scrapling().await;
                }
                if alive() {
                    draw();
                }
            });
        }
        if has_updates && js_sys::Date::now() >= runtime().borrow().update_next {
            runtime().borrow_mut().update_next = f64::INFINITY;
            spawn_local(async {
                let _ = run_update("status", "").await;
            });
        }
    }) as Box<dyn FnMut()>);
    let id = window().set_interval_with_callback_and_timeout_and_arguments_0(
        callback.as_ref().unchecked_ref(),
        1000,
    )?;
    runtime().borrow_mut().timers.push(id);
    runtime().borrow_mut().timer_callbacks.push(callback);
    if snapshot().update_bridge.is_some() {
        spawn_local(async {
            let _ = run_update("status", "").await;
        });
    }
    Ok(())
}
pub(super) fn js_value(v: &JsValue) -> Option<Value> {
    js_sys::JSON::stringify(v)
        .ok()
        .and_then(|s| s.as_string())
        .and_then(|s| serde_json::from_str(&s).ok())
}
pub(super) fn listen(
    target: web_sys::EventTarget,
    event: &str,
    callback: impl FnMut(Event) + 'static,
) {
    let callback = Closure::wrap(Box::new(callback) as Box<dyn FnMut(Event)>);
    let _ = target.add_event_listener_with_callback(event, callback.as_ref().unchecked_ref());
    runtime()
        .borrow_mut()
        .listeners
        .push((target, event.into(), callback));
}
#[wasm_bindgen]
pub fn shutdown() {
    theme_sweep::stop(false);
    RUNTIME.with(|r| {
        if let Some(runtime) = r.borrow_mut().take() {
            runtime.borrow_mut().disposed = true;
            runtime
                .borrow_mut()
                .controllers
                .iter()
                .for_each(AbortController::abort);
            drop(runtime);
        }
    });
}
pub fn draw() {
    if !alive() {
        return;
    }
    let doc = document();
    let Some(root) = doc.get_element_by_id("root") else {
        return;
    };
    let active = doc.active_element();
    let focus = active.as_ref().map(Element::id).unwrap_or_default();
    let selection = active
        .as_ref()
        .and_then(|el| el.dyn_ref::<HtmlInputElement>())
        .map(|el| {
            (
                el.selection_start().ok().flatten(),
                el.selection_end().ok().flatten(),
            )
        })
        .or_else(|| {
            active
                .as_ref()
                .and_then(|el| el.dyn_ref::<HtmlTextAreaElement>())
                .map(|el| {
                    (
                        el.selection_start().ok().flatten(),
                        el.selection_end().ok().flatten(),
                    )
                })
        });
    let (markup, theme, commands, approval, audit_open, unchanged) = {
        let r = runtime();
        let r = r.borrow();
        let a = &r.state;
        let markup = render::app(a);
        let unchanged = markup == r.last_markup && a.theme == r.last_theme;
        (
            markup,
            a.theme.clone(),
            a.modal == "commands",
            !a.update_approval.is_null(),
            !a.audit_target.is_empty(),
            unchanged,
        )
    };
    if unchanged {
        return;
    }
    const SCROLL_SELECTORS: [&str; 10] = [
        ".ps-drawer-body",
        ".ps-modal",
        ".ps-modal > div",
        ".ps-editor-body",
        ".ps-summary",
        ".ps-main",
        "#main-content",
        ".ps-table-wrap",
        ".ps-scroll",
        ".ps-audit-findings",
    ];
    let saved_scroll: Vec<(&str, Vec<(i32, i32)>)> = SCROLL_SELECTORS
        .iter()
        .map(|sel| {
            let mut offsets = Vec::new();
            if let Ok(nodes) = root.query_selector_all(sel) {
                for i in 0..nodes.length() {
                    if let Some(el) = nodes.item(i).and_then(|n| n.dyn_into::<Element>().ok()) {
                        offsets.push((el.scroll_top(), el.scroll_left()));
                    }
                }
            }
            (*sel, offsets)
        })
        .collect();
    let drawer_was_open = root
        .query_selector(".ps-drawer, .ps-audit-drawer")
        .ok()
        .flatten()
        .is_some();
    let modal_was_open = root.query_selector(".ps-modal").ok().flatten().is_some();
    let editor_was_open = root.query_selector(".ps-editor").ok().flatten().is_some();
    let overlay_was_open = root
        .query_selector(".ps-overlay, .ps-cmd-scrim")
        .ok()
        .flatten()
        .is_some();
    if let Some(html) = doc.document_element() {
        let _ = html.set_attribute("data-theme", &theme);
    }
    root.set_inner_html(&markup);
    {
        let r = runtime();
        let mut r = r.borrow_mut();
        r.last_markup = markup;
        r.last_theme = theme;
    }
    let mark_steady = |sel: &str| {
        if let Ok(nodes) = root.query_selector_all(sel) {
            for i in 0..nodes.length() {
                if let Some(el) = nodes.item(i).and_then(|n| n.dyn_into::<Element>().ok()) {
                    let cls = el.get_attribute("class").unwrap_or_default();
                    if !cls.split_whitespace().any(|c| c == "ps-steady") {
                        let _ = el.set_attribute("class", &format!("{cls} ps-steady"));
                    }
                }
            }
        }
    };
    if overlay_was_open {
        mark_steady(".ps-overlay, .ps-cmd-scrim");
    }
    if drawer_was_open {
        mark_steady(".ps-drawer, .ps-audit-drawer");
    }
    if modal_was_open {
        mark_steady(".ps-modal, .ps-pop");
    }
    if editor_was_open {
        mark_steady(".ps-editor");
    }
    for (sel, offsets) in saved_scroll {
        if offsets.is_empty() {
            continue;
        }
        if let Ok(nodes) = root.query_selector_all(sel) {
            for (i, (top, left)) in offsets.into_iter().enumerate() {
                if (top != 0 || left != 0)
                    && let Some(el) = nodes
                        .item(i as u32)
                        .and_then(|n| n.dyn_into::<Element>().ok())
                {
                    el.set_scroll_top(top);
                    el.set_scroll_left(left);
                }
            }
        }
    }
    if let Ok(images) = root.query_selector_all("img.ps-ext-logo") {
        for i in 0..images.length() {
            if let Some(img) = images.item(i).and_then(|n| n.dyn_into::<Element>().ok()) {
                let url = img.get_attribute("src").unwrap_or_default();
                listen(img.into(), "error", move |_| {
                    change(|a| a.icons.retain(|_, value| value != &url));
                    let _ = web_sys::Url::revoke_object_url(&url);
                    draw();
                });
            }
        }
    }
    let target = doc
        .get_element_by_id("close-editor-error")
        .or_else(|| {
            if focus.is_empty() {
                None
            } else {
                doc.get_element_by_id(&focus)
            }
        })
        .or_else(|| {
            if matches!(
                focus.as_str(),
                "close-editor-error" | "clear-profile-search" | "retry-view"
            ) {
                doc.get_element_by_id("profile-search")
                    .or_else(|| doc.query_selector(".ps-navitem.active").ok().flatten())
            } else if commands {
                doc.get_element_by_id("command-query")
            } else if audit_open {
                doc.get_element_by_id("close-audit")
            } else if approval {
                doc.query_selector(".ps-update-dialog button")
                    .ok()
                    .flatten()
            } else {
                None
            }
        });
    if let Some(el) = target {
        if let Some(h) = el.dyn_ref::<HtmlElement>() {
            let _ = h.focus();
        }
        if let Some((Some(start), Some(end))) = selection {
            if let Some(i) = el.dyn_ref::<HtmlInputElement>() {
                let _ = i.set_selection_range(start, end);
            }
            if let Some(i) = el.dyn_ref::<HtmlTextAreaElement>() {
                let _ = i.set_selection_range(start, end);
            }
        }
    }
}
pub(super) fn restore_last_focus() {
    let prev = {
        let rt = runtime();
        let mut r = rt.borrow_mut();
        std::mem::take(&mut r.last_focus)
    };
    let target = if prev.is_empty() {
        document().query_selector(".ps-cmd-trigger").ok().flatten()
    } else {
        document()
            .get_element_by_id(&prev)
            .or_else(|| document().query_selector(".ps-cmd-trigger").ok().flatten())
    };
    if let Some(el) = target.and_then(|n| n.dyn_into::<HtmlElement>().ok()) {
        let _ = el.focus();
    }
}
fn trap_focus(key: &KeyboardEvent) {
    let Ok(Some(dialog)) = document().query_selector(r#"[role="dialog"][aria-modal="true"]"#)
    else {
        return;
    };
    let Ok(nodes) = dialog.query_selector_all(
        r#"button:not(:disabled), input:not(:disabled), select:not(:disabled), textarea:not(:disabled), a[href], [tabindex]:not([tabindex="-1"])"#,
    ) else {
        return;
    };
    let Some(first) = nodes.item(0) else { return };
    let Some(last) = nodes.item(nodes.length().saturating_sub(1)) else {
        return;
    };
    let active = document().active_element();
    let target = if key.shift_key()
        && active
            .as_ref()
            .is_some_and(|e| e.is_same_node(Some(&first)))
    {
        Some(last)
    } else if !key.shift_key() && active.as_ref().is_some_and(|e| e.is_same_node(Some(&last))) {
        Some(first)
    } else {
        None
    };
    if let Some(target) = target.and_then(|n| n.dyn_into::<HtmlElement>().ok()) {
        key.prevent_default();
        let _ = target.focus();
    }
}
pub(super) async fn connect(retry: bool) {
    if retry {
        let a = snapshot();
        if a.mode != "startup-error" || !a.startup_reconnect || a.busy {
            return;
        }
        change(|a| a.busy = true);
        draw();
    }
    let state = health().await;
    if !alive() || (!retry && snapshot().mode == "startup-error") {
        return;
    }
    match state {
        "locked" => change(|a| {
            a.mode = "locked".into();
            a.auth_error.clear();
            a.form = json!({"token":auth()});
        }),
        "off" if !retry => change(|a| a.mode = "demo".into()),
        "off" => {}
        _ => {
            if retry {
                change(|a| {
                    a.mode = "connecting".into();
                    a.auth_error.clear();
                });
            }
            let profiles = refresh().await;
            if profiles
                .as_ref()
                .is_ok_and(|_| snapshot().mode != "startup-error")
            {
                if let Ok(e) = request("GET", "/api/engines", None).await {
                    change(|a| a.engines = e);
                }
                let _ = refresh_config().await;
            }
            change(|a| {
                if a.mode == "connecting" {
                    a.mode = "live".into();
                    if a.view == "profiles" {
                        a.view_error = profiles.err().map(|err| err.message);
                    }
                }
            });
        }
    }
    if retry {
        change(|a| a.busy = false);
    }
    draw();
}
