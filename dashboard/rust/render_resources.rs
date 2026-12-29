use super::*;

pub(crate) fn engine_install_command(id: &str) -> Option<&'static str> {
    match id {
        "cloak" | "camoufox" | "patchright" => Some(
            "cargo run --manifest-path tools/xtask/Cargo.toml --locked -- provision-resources build/vendor-resources",
        ),
        _ => None,
    }
}

pub(super) fn engines(a: &App) -> String {
    let mut o = String::from(r#"<div class="ps-scroll">"#);
    o.push_str(&head(
        "Engines & Scrapling",
        "Manage browser backends, updates, and authorized extraction.",
    ));
    o.push_str(&update_panel(a));
    o.push_str(&parity::integrations(a));
    o.push_str(&cloak(a));
    for (recommended, title) in [(true, "Recommended"), (false, "Also available")] {
        o.push_str(&section(title));
        o.push_str(r#"<div class="ps-eng-grid">"#);
        for (id, label) in ENGINES {
            let rec = ["cloak", "camoufox"].contains(&id);
            if rec != recommended {
                continue;
            }
            let (kind, desc, docs) = match id {
                "cloak" => (
                    "Chromium browser",
                    "Uses the separately licensed CloakBrowser executable.",
                    "https://github.com/CloakHQ/CloakBrowser",
                ),
                "camoufox" => (
                    "Firefox browser",
                    "Opens a Camoufox session through its compatible driver.",
                    "https://github.com/daijro/camoufox",
                ),
                "patchright" => (
                    "Chromium SDK",
                    "Opens a compatible Chromium session through the Patchright SDK.",
                    "https://github.com/Kaliiiiiiiiii-Vinyzu/patchright",
                ),
                _ => (
                    "Chromium SDK",
                    "Opens the matched Chromium build through the Playwright SDK.",
                    "",
                ),
            };
            let installed = if a.engines[id] == true {
                "SDK installed"
            } else if a.engines[id] == false {
                "SDK missing"
            } else {
                "SDK status unknown"
            };
            let _ = write!(
                o,
                r#"<div class="ps-eng-card{}"><div class="ps-eng-card-top"><div><div class="ps-eng-name">{label} {}</div><div class="ps-eng-kind">{kind}</div></div><span class="ps-eng-status">{installed}</span></div><div class="ps-strength">Stealth <div class="ps-strength-bars">{}</div></div><p class="ps-eng-desc">{desc}</p><div class="ps-eng-builtin">{}</div>{}{}</div>"#,
                if rec { " featured" } else { "" },
                if rec {
                    r#"<span class="ps-rec">★ Recommended</span>"#
                } else {
                    ""
                },
                (1..=4)
                    .map(|n| format!(
                        r#"<span class="ps-sb{}"></span>"#,
                        if n <= if rec {
                            4
                        } else if id == "patchright" {
                            3
                        } else {
                            2
                        } {
                            " on"
                        } else {
                            ""
                        }
                    ))
                    .collect::<String>(),
                if id == "cloak" {
                    "Review the exact vendor download above."
                } else if id == "playwright" {
                    "Portable packages include the matched SDK and Chromium."
                } else {
                    "The manager uses bundled browser resources or a compatible path configured through the CLI."
                },
                engine_install_command(id).map_or_else(String::new, |command| {
                    format!(
                        r#"<div class="ps-eng-install-label">Native resources (source checkout)</div><div class="ps-eng-install"><code>{}</code><button type="button" id="copy-engine-{id}" data-action="copy-engine-install" data-id="{id}" aria-label="Copy {label} native resource setup command">Copy</button></div><p class="ps-set-note">Run from the repository root, then configure the resource paths in the <a href="https://github.com/KiaroSama/Numera-Browser/blob/main/docs/setup.md#explicit-browser-resources" data-action="open-external" data-id="https://github.com/KiaroSama/Numera-Browser/blob/main/docs/setup.md#explicit-browser-resources" target="_blank" rel="noreferrer">Numera setup guide</a>. This prepares the matched drivers and available bundled browsers. Cloak's browser needs separate approval above.</p>"#,
                        escape(command)
                    )
                }),
                if docs.is_empty() {
                    String::new()
                } else {
                    format!(
                        r#"<a class="ps-eng-docs" href="{docs}" target="_blank" rel="noreferrer">Vendor documentation →</a>"#
                    )
                }
            );
        }
        o.push_str("</div>");
    }
    o.push_str("</div>");
    o
}
pub fn cloak(a: &App) -> String {
    let mut o = String::from(
        r#"<section class="ps-set-card ps-update-panel" aria-label="Cloak browser acquisition"><h3 class="ps-set-h">Cloak browser download</h3><p class="ps-set-note">The proprietary browser is not bundled. Review the vendor target before approving its download; opening a profile does not grant download consent.</p>"#,
    );
    if !a.live() {
        o.push_str("<p>Connect the manager to review locally installed SDK metadata.</p>");
    } else {
        o.push_str(&button(
            "cloak-review",
            "",
            "Review Cloak download",
            "ps-btn ghost sm",
            a.busy,
        ));
        let v = &a.cloak;
        if v.is_object() {
            let _ = write!(
                o,
                r#"<div class="ps-update-offer"><p>SDK {} · browser {} · {}</p><p class="ps-set-note">{}</p>"#,
                e(&v["sdk"]),
                e(&v["version"]),
                e(&v["platform"]),
                if !s(v, "reason").is_empty() {
                    e(&v["reason"])
                } else {
                    e(&v["notice"])
                }
            );
            if v["installed"] == true {
                o.push_str("<p>A browser is already available locally. Vendor background updates are disabled.</p>");
            } else if v["available"] == true && !s(v, "offer_id").is_empty() {
                let _ = write!(
                    o,
                    r#"<label class="ps-set-note"><input type="checkbox" data-action="cloak-consent" {} {}> I approve downloading this exact target directly from the vendor under its license.</label>{}"#,
                    if a.cloak_approved { "checked" } else { "" },
                    if a.busy { "disabled" } else { "" },
                    button(
                        "cloak-acquire",
                        "",
                        "Approve vendor download",
                        "ps-btn primary sm",
                        !a.cloak_approved || a.busy
                    )
                );
            }
            o.push_str("</div>");
        }
    }
    if a.busy {
        o.push_str(
            r#"<p class="ps-set-note" role="status">Waiting for the owned vendor operation…</p>"#,
        );
    }
    o.push_str("</section>");
    o
}
pub(super) fn extensions(a: &App) -> String {
    let mut o = String::from(r#"<div class="ps-scroll">"#);
    o.push_str(&head(
        "Extensions",
        "Default unpacked Chromium extensions added to every new profile.",
    ));
    o.push_str(&section("Default set"));
    o.push_str(&input(
        "form",
        "extension",
        "Chrome Web Store link or unpacked extension folder",
        &a.form["extension"],
        "text",
        "Chrome Web Store link, or C:\\path\\to\\unpacked-extension",
    ));
    o.push_str(&primary(
        "add-extension",
        if s(&a.form, "extension").to_lowercase().starts_with("http") {
            "Install"
        } else {
            "Add"
        },
        a.busy || s(&a.form, "extension").trim().is_empty(),
    ));
    let paths = strings(&a.config["default_extensions"]);
    if paths.is_empty() {
        o.push_str(r#"<div class="ps-empty">No default extensions yet.</div>"#);
    } else {
        o.push_str(r#"<div class="ps-ext-list"><div class="ps-ext-head">Name</div>"#);
        for path in &paths {
            let meta = a.extensions.iter().find(|m| s(m, "path") == path);
            let name = meta.and_then(|m| m["name"].as_str()).unwrap_or(path);
            let _ = write!(
                o,
                r#"<div class="ps-ext-row"><span class="ps-ext-ic">{}</span><span class="ps-ext-named"><b>{}</b><code class="ps-mono ps-ext-sub">{}</code></span>{}</div>"#,
                a.icons
                    .get(path)
                    .map(|url| format!(r#"<img class="ps-ext-logo" src="{}" alt="">"#, escape(url)))
                    .unwrap_or_else(|| icon("extensions")),
                escape(name),
                escape(path),
                action(
                    "remove-extension",
                    path,
                    &format!("Remove {name}"),
                    "delete",
                    a.busy
                )
            );
        }
        o.push_str("</div>");
        o.push_str(&subhead("Apply to existing profiles","Adds anything missing. Extensions a profile already has are kept — nothing is removed."));
        o.push_str(&button(
            "apply-extensions",
            "",
            "Apply to all",
            "ps-btn ghost",
            a.busy || !a.live(),
        ));
    }
    o.push_str(&hint(
        "Chromium extensions do not load in Firefox-family engines; camoufox ignores this list.",
    ));
    if !a.live() {
        o.push_str(&hint(
            "Demo mode — the engine is not running, so changes here are not saved.",
        ));
    }
    o.push_str("</div>");
    o
}
fn proxy_keep(p: &Value, tab: &str) -> bool {
    match tab {
        "errors" => p["archived"] != true && s(p, "status") == "failed",
        "archive" => p["archived"] == true,
        _ => p["archived"] != true,
    }
}
pub fn proxies(a: &App) -> String {
    let mut o = String::from(r#"<div class="ps-scroll">"#);
    if !a.live() {
        o.push_str(&head(
            "Proxies",
            "Start the engine to import, test, and assign proxies.",
        ));
        o.push_str(&hint("Start the engine (Numera-Browser-cli serve) to import, test and assign a real proxy pool. Showing proxies in use by current profiles."));
        o.push_str(&hint(&format!(
            "Supported import formats (8): {}",
            PROXY_FORMATS.join(" · ")
        )));
        o.push_str(r#"<table class="ps-table"><thead><tr><th>Host</th><th>Type</th><th>Country</th><th>Used by</th></tr></thead><tbody>"#);
        let mut seen = std::collections::BTreeSet::new();
        for p in &a.profiles {
            let x = &p["proxy"];
            if x.is_object() && seen.insert(s(x, "host")) {
                let _ = write!(
                    o,
                    r#"<tr><td>{}:{}</td><td>{}</td><td>{}</td><td>{}</td></tr>"#,
                    e(&x["host"]),
                    e(&x["port"]),
                    e(&x["type"]),
                    e(&x["country"]),
                    a.profiles
                        .iter()
                        .filter(|p| p["proxy"]["host"] == x["host"])
                        .count()
                );
            }
        }
        o.push_str("</tbody></table></div>");
        return o;
    }
    o.push_str(r#"<h1 class="ps-sr-only">Proxies</h1><div class="gl-proxies-head"><div class="gl-pill-tabs" role="tablist" aria-label="Proxy lists">"#);
    for (key, label) in [
        ("all", "All proxies"),
        ("errors", "Errors"),
        ("archive", "Archive"),
    ] {
        let n = a.pool.iter().filter(|p| proxy_keep(p, key)).count();
        o.push_str(&button(
            "proxy-tab",
            key,
            &format!(r#"{label} <span class="ps-view-tab-count">{n}</span>"#),
            if a.pool_tab == key {
                "gl-pill-tab active"
            } else {
                "gl-pill-tab"
            },
            false,
        ));
    }
    o.push_str(r#"</div><div class="gl-head-right">"#);
    o.push_str(&button(
        "open-add-custom-proxy",
        "",
        "+ Add proxy",
        "ps-btn primary sm",
        a.busy,
    ));
    for (act, label) in [
        ("test-all-proxies", "Test all"),
        ("export-all-proxies", "Export"),
        ("assign-proxies", "Assign to profiles"),
        ("import-proxies", "Import proxies"),
    ] {
        o.push_str(&button(
            act,
            "",
            label,
            "ps-btn ghost sm",
            a.busy || (a.pool.is_empty() && act != "import-proxies"),
        ));
    }
    o.push_str("</div></div>");
    if !a.pool_selected.is_empty() {
        let _ = write!(
            o,
            r#"<div class="ps-bulkbar"><span>{} selected</span>"#,
            a.pool_selected.len()
        );
        for (act, label) in [
            ("test-proxies", "Test"),
            ("rotate-proxies", "Rotate"),
            ("export-proxies", "Export"),
            (
                "archive-proxies",
                if a.pool_tab == "archive" {
                    "Restore"
                } else {
                    "Archive"
                },
            ),
            ("delete-proxies", "Delete"),
            ("clear-proxies", "Clear"),
        ] {
            o.push_str(&button(act, "", label, "", a.busy));
        }
        o.push_str("</div>");
    }
    let rows = a
        .pool
        .iter()
        .filter(|p| proxy_keep(p, &a.pool_tab))
        .collect::<Vec<_>>();
    if rows.is_empty() {
        o.push_str(r#"<div class="ps-empty">No proxies yet.</div>"#);
    } else {
        let all = rows.iter().all(|p| a.pool_selected.contains(s(p, "id")));
        let _ = write!(
            o,
            r#"<table class="ps-table gl-proxies-table"><thead><tr><th class="gl-col-chk"><input type="checkbox" aria-label="Select every proxy" data-action="select-all-proxies" {}></th><th class="gl-px-name">Name</th><th class="gl-px-state">State</th><th class="gl-px-prof">Connected profiles</th><th class="gl-px-country">Country</th><th class="gl-px-host">Host</th><th class="gl-px-port">Port</th><th class="gl-px-type">Connection type</th><th class="gl-px-login">Login</th><th class="gl-px-pass">Password</th><th class="gl-col-actions" aria-label="Actions"></th></tr></thead><tbody>"#,
            if all { "checked" } else { "" }
        );
        for p in rows {
            let id = s(p, "id");
            let label = if !s(p, "label").is_empty() {
                s(p, "label")
            } else if !s(p, "country").is_empty() {
                s(p, "country")
            } else {
                s(p, "host")
            };
            let pass = text(&p["pass"]);
            let secret = if a.reveal.contains(id) {
                escape(&pass)
            } else {
                "•".repeat(pass.chars().count().min(10))
            };
            let _ = write!(
                o,
                r#"<tr><td class="gl-col-chk"><input type="checkbox" data-action="select-proxy" data-id="{}" aria-label="Select {}" {}></td><td class="gl-px-name">{}</td><td class="gl-px-state"><span class="gl-proxy-chip ps-pill {}" title="{}">{}</span></td><td class="gl-px-prof">{}</td><td class="gl-px-country">{}</td><td class="gl-px-host ps-mono">{}</td><td class="gl-px-port">{}</td><td class="gl-px-type">{}</td><td class="gl-px-login">{}</td><td class="gl-px-pass"><span class="ps-secret"><code>{secret}</code>{}{}</span></td><td class="gl-col-actions"><div class="ps-actions gl-hover-actions">{}{}{}{}{}</div></td></tr>"#,
                escape(id),
                escape(label),
                if a.pool_selected.contains(id) {
                    "checked"
                } else {
                    ""
                },
                escape(label),
                if s(p, "status") == "ok" {
                    "ok"
                } else if s(p, "status") == "failed" {
                    "warn"
                } else {
                    ""
                },
                e(&p["lastCheck"]["error"]),
                match s(p, "status") {
                    "ok" => match p["lastCheck"]["latencyMs"].as_u64() {
                        Some(ms) => format!("Live · {ms} ms"),
                        None => "Live".into(),
                    },
                    "failed" => "Failed".into(),
                    "skipped" => "N/A".into(),
                    _ => "Untested".into(),
                },
                number(p, "profiles"),
                release::country_badge(&p["lastCheck"]),
                e(&p["host"]),
                e(&p["port"]),
                e(&p["type"]),
                e(&p["user"]),
                action(
                    "reveal-proxy",
                    id,
                    if a.reveal.contains(id) {
                        "Hide"
                    } else {
                        "Show"
                    },
                    "search",
                    false
                ),
                action("copy-proxy", id, "Copy", "clone", false),
                action("test-proxy", id, "Test", "refresh", a.busy),
                if !s(p, "rotateUrl").is_empty() {
                    action("rotate-proxy", id, "New exit IP", "refresh", a.busy)
                } else {
                    String::new()
                },
                action(
                    "archive-proxy",
                    id,
                    if p["archived"] == true {
                        "Restore"
                    } else {
                        "Archive"
                    },
                    "folders",
                    a.busy
                ),
                action("edit-proxy", id, "Edit", "edit", a.busy),
                action("delete-proxy", id, "Delete", "delete", a.busy)
            );
        }
        o.push_str("</tbody></table>");
    }
    o.push_str("</div>");
    o
}
