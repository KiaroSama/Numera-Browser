use super::*;
pub fn modal(a: &App) -> String {
    if crate::render::gologin_modals::handles(&a.modal) {
        return crate::render::gologin_modals::render(a);
    }
    if a.modal == "commands" {
        let items = a.commands();
        let active_idx = if items.is_empty() {
            0
        } else {
            a.command_index.min(items.len() - 1)
        };
        let active_desc = if items.is_empty() {
            String::new()
        } else {
            format!(r#" aria-activedescendant="cmd-opt-{active_idx}""#)
        };
        let expanded = !items.is_empty();
        let mut o = format!(
            r#"<div class="ps-cmd-scrim"><div class="ps-cmd" role="dialog" aria-modal="true" aria-label="Command palette"><div class="ps-cmd-in">{}<input id="command-query" role="combobox" aria-label="Search commands, profiles, and proxies" aria-expanded="{expanded}" aria-controls="command-listbox" aria-autocomplete="list"{active_desc} data-scope="app" data-field="command" placeholder="Search commands, profiles, and proxies…" value="{}"><kbd class="ps-kbd">Esc</kbd><button type="button" class="ps-iconbtn sm" data-action="close-modal" aria-label="Close command palette">{}</button></div>"#,
            icon_at("search", 15),
            escape(&a.command),
            icon_at("x", 14)
        );
        if items.is_empty() {
            o.push_str(r#"<div id="command-listbox" role="listbox" aria-label="Command results" class="ps-cmd-list" hidden></div><div class="ps-cmd-empty" role="status">No matching commands or profiles.</div>"#);
        } else {
            o.push_str(
                r#"<div id="command-listbox" role="listbox" aria-label="Command results" class="ps-cmd-list">"#,
            );
            for (i, (label, kind, _)) in items.iter().enumerate() {
                let selected = active_idx == i;
                let tag = match kind.as_str() {
                    "nav" => "View",
                    "edit" => "Profile",
                    "audit-profile" => "Audit",
                    "run" => "Session",
                    "profile-tab" => "Trash",
                    _ => "Action",
                };
                let _ = write!(
                    o,
                    r#"<button type="button" id="cmd-opt-{i}" role="option" aria-selected="{selected}" class="ps-cmd-item{}" data-action="command" data-id="{i}"><span>{}</span><span class="ps-cmd-kind">{tag}</span></button>"#,
                    if selected { " on" } else { "" },
                    escape(label)
                );
            }
            o.push_str("</div>");
        }
        o.push_str(
            r#"<div class="ps-cmd-foot"><span>↑↓ Navigate · Home/End Jump · Enter Run · Esc Close</span><span>Ctrl K</span></div></div></div>"#,
        );
        return o;
    }
    let (title, body, action, label, disabled) = match a.modal.as_str() {
        "bulk" => {
            let b = &a.batch;
            let mut body = row(input(
                "batch",
                "count",
                "How many (up to 10,000)",
                &json!(b.count),
                "number",
                "",
            ) + &select(
                "batch",
                "engine",
                "Launch engine",
                &json!(b.engine),
                engine_opts("— engine default —"),
                false,
            ));
            for (key, label, options, selected) in [
                (
                    "os",
                    "Operating systems (spread across)",
                    OS.to_vec(),
                    b.os.clone(),
                ),
                (
                    "countries",
                    "Countries / locales (spread across)",
                    COUNTRIES.to_vec(),
                    b.countries.clone(),
                ),
                (
                    "versions",
                    "Browser versions (Chrome)",
                    VERSIONS.to_vec(),
                    b.versions.clone(),
                ),
            ] {
                let _ = write!(
                    body,
                    r#"<div class="ps-field" role="group" aria-label="{label}"><span class="ps-flabel">{label}</span><div class="ps-chiprow">"#
                );
                for v in options {
                    body.push_str(&button(
                        "batch-chip",
                        &format!("{key}|{v}"),
                        v,
                        if selected.contains(&v.to_string()) {
                            "ps-chip-btn on"
                        } else {
                            "ps-chip-btn"
                        },
                        false,
                    ));
                }
                body.push_str("</div></div>");
            }
            for (key, label, value, kind) in [
                ("prefix", "Name prefix", json!(b.prefix), "text"),
                ("start", "Start number", json!(b.start), "number"),
                ("tags", "Tags", json!(b.tags), "text"),
            ] {
                body.push_str(&input("batch", key, label, &value, kind, ""));
            }
            body.push_str(&toggle(
                "batch-randomize",
                "",
                if b.randomize {
                    "Randomized per profile"
                } else {
                    "Fixed per OS"
                },
                b.randomize,
                false,
            ));
            let mut names = b.names();
            let first = escape(&names.next().unwrap_or_default());
            let range = names
                .next_back()
                .map_or(first.clone(), |last| format!("{first} … {}", escape(&last)));
            let _ = write!(
                body,
                r#"<p class="ps-hint ps-batch-preview" role="status">Preview: <strong>{range}</strong> · OS: {} · Countries: {}</p>"#,
                escape(&b.os.join(" / ")),
                escape(&b.countries.join(" / "))
            );
            body.push_str(&hint("These are created without a proxy. Attach real proxies in bulk from Proxies → Assign to profiles."));
            (
                "Generate profiles at scale".into(),
                body,
                "create-batch",
                if a.busy {
                    format!("Creating {}/{}…", a.batch_progress, b.count)
                } else {
                    format!("Create {} profiles", b.count)
                },
                a.busy,
            )
        }
        "sync" => {
            let mut body = select(
                "form",
                "engine",
                "Launch engine",
                &a.form["engine"],
                engine_opts("— leave unchanged —"),
                false,
            );
            let mut locale = vec![(String::new(), "— leave unchanged —".into())];
            locale.extend(LOCALES.map(|(v, _)| (v.into(), v.into())));
            body.push_str(&select(
                "form",
                "locale",
                "Locale (moves timezone too)",
                &a.form["locale"],
                locale,
                false,
            ));
            let mut folders = vec![(String::new(), "— leave unchanged —".into())];
            folders.extend(a.folders().into_iter().map(|f| (f.clone(), f)));
            body.push_str(&select(
                "form",
                "folder",
                "Move to folder",
                &a.form["folder"],
                folders,
                false,
            ));
            body.push_str(&input(
                "form",
                "tags",
                "Add tags (comma separated)",
                &a.form["tags"],
                "text",
                "q3-campaign",
            ));
            body.push_str(&hint("Blank fields are left alone, so you can run this again later to change one more thing."));
            (
                format!(
                    "Edit {} profiles · Change once, apply to all",
                    a.selected_profiles().len()
                ),
                body,
                "apply-sync",
                format!("Apply to {}", a.selected_profiles().len()),
                a.busy || sync_patch(&a.form).as_object().is_none_or(|m| m.is_empty()),
            )
        }
        "edit-proxy" => {
            let mut body = String::new();
            for (key, label) in [
                ("label", "Name"),
                ("country", "Country"),
                ("host", "Host"),
                ("port", "Port"),
                ("user", "Login"),
                ("pass", "Password"),
                ("rotateUrl", "Change-IP URL (rotating proxies)"),
            ] {
                body.push_str(&input(
                    "form",
                    key,
                    label,
                    &a.form[key],
                    if key == "pass" { "password" } else { "text" },
                    "",
                ));
            }
            body.push_str(&select(
                "form",
                "type",
                "Type",
                &a.form["type"],
                opts(&["HTTP", "HTTPS", "SOCKS5", "SOCKS4"]),
                false,
            ));
            (
                "Edit proxy".into(),
                body,
                "save-proxy",
                "Save".into(),
                a.busy,
            )
        }
        "import-proxies" => (
            "Import proxies".into(),
            textarea(
                "form",
                "text",
                "Paste one proxy per line",
                &a.form["text"],
                9,
                "host:port\nhost:port:user:pass\nsocks5://host:port",
            ) + &btn("load-proxy-file", "", "Load from file")
                + &hint(&format!(
                    "Supported import formats (8): {}",
                    PROXY_FORMATS.join(" · ")
                )),
            "add-proxies",
            "Add proxies".into(),
            a.busy || s(&a.form, "text").trim().is_empty(),
        ),
        "rename-folder" => (
            "Rename folder".into(),
            input("form", "to", "Folder name", &a.form["to"], "text", ""),
            "commit-folder",
            "Rename".into(),
            a.busy || s(&a.form, "to").trim().is_empty(),
        ),
        _ => (
            s(&a.form, "title").into(),
            format!("<p>{}</p>", e(&a.form["body"])),
            "confirm",
            text(&a.form["label"]),
            a.busy,
        ),
    };
    format!(
        r#"<div class="ps-overlay center"><div class="ps-modal ps-pop" role="dialog" aria-modal="true" aria-labelledby="ps-modal-title"><div class="ps-drawer-h"><h2 id="ps-modal-title" class="ps-drawer-title">{}</h2>{}</div><div style="padding:20px;max-height:65vh;overflow:auto">{body}</div><div class="ps-drawer-foot">{}{}</div></div></div>"#,
        escape(&title),
        button("close-modal", "", &icon("x"), "ps-x", a.busy),
        button("close-modal", "", "Cancel", "ps-btn ghost", a.busy),
        button(
            action,
            "",
            &escape(&label),
            if a.modal == "confirm" {
                "ps-btn danger"
            } else {
                "ps-btn primary"
            },
            disabled
        )
    )
}
