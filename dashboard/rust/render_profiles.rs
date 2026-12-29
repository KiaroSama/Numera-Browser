use super::*;
use ferrav::{Avatar, ColorOptions};
pub fn profiles(a: &App) -> String {
    let mut o = String::with_capacity(8192);
    let is_trash = a.profile_tab == "trash";
    let filtered = a.filtered();
    let active_filters = a.filters.values().filter(|value| !value.is_empty()).count();
    let filter_label = if active_filters == 0 {
        "Filter".into()
    } else {
        format!("Filter · {active_filters}")
    };
    let show_env = a.profile_columns.iter().any(|k| k == "environment");
    let show_eng = a.profile_columns.iter().any(|k| k == "engine");
    let show_aud = a.profile_columns.iter().any(|k| k == "audit");
    let show_last = a.profile_columns.iter().any(|k| k == "lastActive");
    let _ = write!(
        o,
        r#"<div class="ps-profiles-head gl-profiles-head"><h1 class="ps-sr-only">{}</h1><div class="gl-head-left">"#,
        escape(&a.folder),
    );
    if !is_trash {
        let _ = write!(
            o,
            r#"<div class="gl-search-inline{}"><button type="button" class="gl-icon-btn" data-action="focus-profile-search" aria-label="Search profiles" title="Search profiles">{}</button><input id="profile-search" aria-label="Search profiles and tags" placeholder="Search…" data-scope="app" data-field="query" value="{}"></div>"#,
            if a.query.is_empty() { "" } else { " has-query" },
            icon_at("search", 15),
            escape(&a.query),
        );
    }
    let _ = write!(
        o,
        r#"<nav class="ps-view-tabs gl-pill-tabs" aria-label="Profile lists"><button type="button" aria-current="{}" class="ps-view-tab gl-pill-tab{}" data-action="profile-tab" data-id="active">All profiles <span class="ps-view-tab-count">{}</span></button><button type="button" aria-current="{}" class="ps-view-tab gl-pill-tab{}" data-action="profile-tab" data-id="trash">Trash <span class="ps-view-tab-count">{}</span></button></nav>"#,
        if is_trash { "false" } else { "page" },
        if is_trash { "" } else { " active" },
        a.profiles.len(),
        if is_trash { "page" } else { "false" },
        if is_trash { " active" } else { "" },
        a.trash.len(),
    );
    let _ = write!(
        o,
        r#"<div class="gl-more-wrap"><button type="button" class="gl-icon-btn" data-action="toggle-more-profiles" aria-label="More profile actions" aria-expanded="{}" title="More actions">{}</button><div class="gl-more-menu{}" role="menu"><button type="button" role="menuitem" data-action="import-profiles">{} Import</button><button type="button" role="menuitem" data-action="bulk">{} Bulk create</button></div></div></div>"#,
        a.profiles_more_open,
        icon_at("more", 15),
        if a.profiles_more_open { " open" } else { "" },
        icon_at("download", 13),
        icon_at("boxes", 13),
    );
    if !is_trash {
        let _ = write!(
            o,
            r#"<div class="gl-head-right"><div class="ps-filter-wrap">{}</div>"#,
            button(
                "filters",
                "",
                &format!("{} {filter_label}", icon_at("filter", 14)),
                if active_filters > 0 {
                    "gl-icon-btn has-badge active"
                } else {
                    "gl-icon-btn"
                },
                false
            )
        );
        let _ = write!(
            o,
            r#"<div class="gl-col-wrap"><button type="button" class="gl-icon-btn{}" data-action="toggle-columns" aria-label="Table columns" aria-expanded="{}" title="Customize columns">{}</button>"#,
            if a.columns_open || !a.profile_columns.is_empty() {
                " active"
            } else {
                ""
            },
            a.columns_open,
            icon_at("columns", 15)
        );
        if a.columns_open {
            o.push_str(r#"<div class="ps-filter-pop gl-col-pop" role="dialog" aria-label="Table columns"><div class="ps-filter-head"><span>Columns</span><button type="button" class="ps-btn ghost sm" data-action="open-columns-modal">All groups</button></div>"#);
            for (key, label) in [
                ("environment", "Environment"),
                ("engine", "Engine"),
                ("audit", "Audit"),
                ("lastActive", "Last active"),
            ] {
                let checked = a.profile_columns.iter().any(|k| k == key);
                let _ = write!(
                    o,
                    r#"<button type="button" role="checkbox" aria-checked="{checked}" class="gl-col-item{}" data-action="toggle-column" data-id="{key}"><span class="gl-col-eye">{}</span><span>{label}</span></button>"#,
                    if checked { " on" } else { "" },
                    icon_at(if checked { "eye" } else { "eye-off" }, 14)
                );
            }
            o.push_str("</div>");
        }
        o.push_str("</div></div>");
    }
    o.push_str("</div>");
    if is_trash {
        o.push_str(&trash::trash_view(a));
        return o;
    }
    let selected = a.selected_profiles();
    if !selected.is_empty() {
        let _ = write!(
            o,
            r#"<div class="ps-bulkbar"><span>{} selected</span>"#,
            selected.len()
        );
        for (key, label) in [
            ("bulk-launch", "Launch"),
            ("sync", "Edit all"),
            ("bulk-warmup", "Warm up"),
            ("export-profiles", "Export"),
            ("delete-selected", "Delete"),
            ("clear-selection", "Clear"),
        ] {
            o.push_str(&button(
                key,
                "",
                label,
                if key == "delete-selected" {
                    "danger"
                } else {
                    ""
                },
                a.busy,
            ));
        }
        for (modal_id, label) in [
            ("bulk-folder", "Folder"),
            ("bulk-tags", "Tags"),
            ("bulk-extensions", "Extensions"),
            ("bulk-bookmarks", "Bookmarks"),
            ("bulk-rename", "Rename"),
        ] {
            o.push_str(&button("open-bulk-modal", modal_id, label, "", a.busy));
        }
        if let Some(cancelling) = a.fleet_stop {
            o.push_str(&button(
                "fleet-stop-cancel",
                "",
                if cancelling {
                    "Waiting for current batch"
                } else {
                    "Cancel remaining stops"
                },
                "ps-btn ghost sm",
                cancelling,
            ));
        } else if a.live() {
            o.push_str(&button(
                "fleet-stop",
                "",
                "Stop selected windows",
                "ps-btn ghost sm",
                a.busy || !selected.iter().any(|p| p["status"] == "running"),
            ));
        }
        o.push_str("</div>");
    }
    if !a.fleet_stop_failures.is_empty() {
        o.push_str(
            r#"<div class="ps-parity" role="status"><h2>Windows not confirmed stopped</h2><ul>"#,
        );
        for (id, error) in &a.fleet_stop_failures {
            let _ = write!(o, "<li>{}: {}</li>", escape(id), escape(error));
        }
        o.push_str("</ul></div>");
    }
    if a.filter_open {
        o.push_str(r#"<div class="ps-filter-pop gl-filter-pop-anchor"><div class="ps-filter-head"><span>Filter profiles</span>"#);
        if active_filters > 0 {
            o.push_str(&button(
                "clear-filters",
                "",
                "Clear all",
                "ps-filter-clear",
                false,
            ));
        }
        o.push_str("</div>");
        for (key, label, options) in [
            ("status", "Status", opts(&["running", "stopped"])),
            (
                "engine",
                "Engine",
                ENGINES.map(|(v, l)| (v.into(), l.into())).to_vec(),
            ),
            ("os", "OS", opts(&OS)),
            (
                "proxy",
                "Proxy",
                vec![
                    ("with".into(), "With proxy".into()),
                    ("without".into(), "Direct".into()),
                ],
            ),
            (
                "tag",
                "Tag",
                a.profiles
                    .iter()
                    .flat_map(|p| strings(&p["tags"]))
                    .collect::<std::collections::BTreeSet<_>>()
                    .into_iter()
                    .map(|t| (t.clone(), t))
                    .collect(),
            ),
        ] {
            let _ = write!(
                o,
                r#"<div class="ps-filter-row"><span class="ps-filter-label">{label}</span><div class="ps-filter-opts">"#
            );
            for (v, l) in options {
                o.push_str(&button(
                    "filter",
                    &format!("{key}|{v}"),
                    &escape(&l),
                    if a.filters.get(key) == Some(&v) {
                        "ps-chip on"
                    } else {
                        "ps-chip"
                    },
                    false,
                ));
            }
            o.push_str("</div></div>");
        }
        o.push_str("</div>");
    }
    o.push_str(r#"<div class="ps-scroll">"#);
    if filtered.is_empty() {
        o.push_str(r#"<div class="ps-empty">"#);
        if !a.profiles.is_empty() && (active_filters > 0 || !a.query.is_empty()) {
            let (criteria, clear) = match (active_filters > 0, a.query.is_empty()) {
                (true, true) => ("filters", "Clear filters"),
                (true, false) => ("search and filters", "Clear search and filters"),
                _ => ("search", "Clear search"),
            };
            let _ = write!(o, "<p>No profiles match your {criteria}.</p>");
            let _ = write!(
                o,
                r#"<button type="button" id="clear-profile-search" class="ps-btn ghost" data-action="clear-search">{clear}</button>"#
            );
        } else {
            o.push_str(if a.profiles.is_empty() {
                "<p>No profiles have been created yet.</p>"
            } else {
                "<p>No profiles in this folder.</p>"
            });
            o.push_str(&primary("new", "Create profile", false));
        }
        o.push_str("</div>");
    } else {
        let all = filtered.iter().all(|p| a.selected.contains(s(p, "id")));
        let _ = write!(
            o,
            r#"<table class="ps-table gl-profiles-table"><thead><tr><th scope="col" class="gl-col-chk"><label class="ps-check-hit"><input type="checkbox" data-action="select-all" aria-label="Select every profile" {}></label></th><th scope="col" class="gl-col-name">Name</th><th scope="col" class="gl-col-state">State</th><th scope="col" class="gl-col-notes">Notes</th><th scope="col" class="gl-col-ptype">Proxy Type</th><th scope="col" class="gl-col-ploc">Proxy &amp; Location</th>"#,
            if all { "checked" } else { "" }
        );
        if show_env {
            o.push_str(r#"<th scope="col" class="gl-col-opt">Environment</th>"#);
        }
        if show_eng {
            o.push_str(r#"<th scope="col" class="gl-col-opt">Engine</th>"#);
        }
        if show_aud {
            o.push_str(r#"<th scope="col" class="gl-col-opt">Audit</th>"#);
        }
        if show_last {
            o.push_str(r#"<th scope="col" class="gl-col-opt">Last active</th>"#);
        }
        o.push_str(&super::gologin_modals::extra_col_headers(
            &a.profile_columns,
        ));
        o.push_str(r#"<th scope="col" class="gl-col-actions" aria-label="Actions"></th></tr></thead><tbody>"#);
        let page = a.page.min(filtered.len().saturating_sub(1) / 100);
        for p in filtered.iter().skip(page * 100).take(100) {
            let id = s(p, "id");
            let report = a.audit_for(p);
            let status_raw = s(p, "status");
            let running = status_raw == "running";
            let status_label = if running { "running" } else { "ready" };
            let pname = text(&p["name"]);
            let _ = write!(
                o,
                r#"<tr class="{}"><td class="gl-col-chk"><label class="ps-check-hit"><input type="checkbox" data-action="select" data-id="{}" aria-label="Select {}" {}></label></td><td class="gl-col-name"><div class="gl-name-cell"><div class="ps-name">{}<div class="gl-name-text">"#,
                if a.selected.contains(id) { "sel" } else { "" },
                escape(id),
                e(&p["name"]),
                if a.selected.contains(id) {
                    "checked"
                } else {
                    ""
                },
                identicon(id)
            );
            if a.rename == id {
                let _ = write!(
                    o,
                    r#"<input class="ps-pname-in" id="rename-profile" data-scope="form" data-field="rename" value="{}" aria-label="Profile name">"#,
                    e(&a.form["rename"])
                );
            } else {
                let _ = write!(
                    o,
                    r#"<button type="button" class="ps-pname editable" title="Click to rename" aria-label="Rename {}" data-action="rename-profile" data-id="{}">{}</button>"#,
                    e(&p["name"]),
                    escape(id),
                    e(&p["name"])
                );
            }
            o.push_str(r#"<div class="ps-tags">"#);
            for tag in list(&p["tags"]) {
                o.push_str(&button(
                    "filter",
                    &format!("tag|{}", text(&tag)),
                    &e(&tag),
                    "ps-tag clickable",
                    false,
                ));
            }
            let _ = write!(
                o,
                r#"</div></div></div><button type="button" class="gl-run-btn{}" data-action="run" data-id="{}" aria-label="{} {}" {}>{}</button></div></td>"#,
                if running { " stop" } else { "" },
                escape(id),
                if running { "Stop" } else { "Run" },
                escape(&pname),
                if a.busy { "disabled" } else { "" },
                if running { "Stop" } else { "Run" }
            );
            let note_first = s(p, "notes").lines().next().unwrap_or("").trim();
            let note_cell = if a.editing_note_profile == id {
                format!(
                    r#"<div class="gl-note-edit"><input class="ps-in" type="text" data-scope="inline-note" data-field="note" value="{}" aria-label="Edit note for {}">{}</div>"#,
                    e(&a.form["inlineNote"]),
                    escape(&pname),
                    button("commit-note", id, "Save", "ps-btn primary sm", false)
                )
            } else {
                format!(
                    r#"<button type="button" class="gl-note-btn" data-action="edit-note" data-id="{}" title="{}">{}</button>"#,
                    escape(id),
                    e(&p["notes"]),
                    if note_first.is_empty() {
                        "Add note".into()
                    } else {
                        escape(note_first)
                    }
                )
            };
            let proxy_type = if p["proxy"].is_object() {
                let ty = s(&p["proxy"], "type").to_ascii_lowercase();
                let co = s(&p["proxy"], "country");
                if co.is_empty() {
                    ty
                } else {
                    format!("{ty} · {co}")
                }
            } else {
                "Direct".into()
            };
            let proxy_label = if p["proxy"].is_object() {
                let host = s(&p["proxy"], "host");
                if host.is_empty() {
                    "Configure proxy".into()
                } else {
                    escape(host)
                }
            } else {
                "Without proxy".into()
            };
            let mut proxy_cell = format!(
                r#"<div class="gl-proxy-cell-wrap"><button type="button" class="gl-proxy-trigger" data-action="quick-proxy" data-id="{}" aria-expanded="{}">{proxy_label}{}</button>"#,
                escape(id),
                a.quick_proxy_profile == id,
                icon_at("chevron-down", 12)
            );
            if a.quick_proxy_profile == id {
                proxy_cell.push_str(r#"<div class="gl-quick-proxy-pop" role="menu" aria-label="Quick proxy selector">"#);
                proxy_cell.push_str(&format!(
                    r#"<button type="button" role="menuitem" data-action="apply-quick-proxy" data-id="{}|"><span>Without proxy</span><span>Direct</span></button>"#,
                    escape(id)
                ));
                for px in &a.pool {
                    let pid = s(px, "id");
                    let _ = write!(
                        proxy_cell,
                        r#"<button type="button" role="menuitem" data-action="apply-quick-proxy" data-id="{}|{}"><span>{}</span><span>{}</span></button>"#,
                        escape(id),
                        escape(pid),
                        escape(s(px, "host")),
                        escape(s(px, "type"))
                    );
                }
                proxy_cell.push_str("</div>");
            }
            proxy_cell.push_str("</div>");
            let _ = write!(
                o,
                r#"<td class="gl-col-state"><span class="gl-state-cell"><span class="gl-state-dot{}" title="{status_label}"></span><span>{}</span></span></td><td class="gl-col-notes">{note_cell}</td><td class="gl-col-ptype">{}</td><td class="gl-col-ploc">{proxy_cell}</td>"#,
                if running { " running" } else { "" },
                if running { "running" } else { "ready" },
                escape(&proxy_type),
            );
            if show_env {
                let _ = write!(
                    o,
                    r#"<td class="gl-col-opt"><div class="ps-env"><span class="ps-os">{}</span><span class="ps-mono{}">{}</span>{}</div></td>"#,
                    e(&p["os"]),
                    if owns_identity(s(p, "engine")) {
                        " dim"
                    } else {
                        ""
                    },
                    if owns_identity(s(p, "engine")) {
                        "Firefox · generated".into()
                    } else {
                        format!(
                            "{} {}",
                            e(&p["browser"]),
                            escape(s(p, "browserVersion").split('.').next().unwrap_or(""))
                        )
                    },
                    if owns_identity(s(p, "engine")) {
                        String::new()
                    } else {
                        format!(r#"<span class="ps-mono dim">{}</span>"#, e(&p["screen"]))
                    },
                );
            }
            if show_eng {
                let _ = write!(
                    o,
                    r#"<td class="gl-col-opt"><span class="ps-engine-chip">{}</span></td>"#,
                    escape(engine_label(s(p, "engine"))),
                );
            }
            if show_aud {
                let _ = write!(
                    o,
                    r#"<td class="gl-col-opt">{}</td>"#,
                    audit::audit_badge(&report, id, &pname),
                );
            }
            if show_last {
                let _ = write!(
                    o,
                    r#"<td class="gl-col-opt ps-mono dim">{}</td>"#,
                    e(&p["lastActive"]),
                );
            }
            o.push_str(&super::gologin_modals::extra_col_cells(
                &a.profile_columns,
                p,
            ));
            let menu_open = a.row_menu_profile == id;
            let _ = write!(
                o,
                r#"<td class="gl-col-actions"><div class="ps-actions gl-hover-actions"><button type="button" class="gl-inline-settings" data-action="drawer" data-id="{}" aria-label="Quick settings for {}" title="Settings">Settings {}</button><div class="gl-row-menu-wrap"><button type="button" class="gl-icon-btn" data-action="row-menu" data-id="{}" aria-label="More actions for {}" aria-expanded="{menu_open}">{}</button>"#,
                escape(id),
                escape(&pname),
                icon_at("chevron-right", 12),
                escape(id),
                escape(&pname),
                icon_at("more", 15),
            );
            if menu_open {
                let ip_item = if a.live() {
                    format!(
                        r#"<button type="button" role="menuitem" data-action="profile-ip-check" data-id="{}">{} Check IP</button>"#,
                        escape(id),
                        icon_at("search", 13)
                    )
                } else {
                    String::new()
                };
                let _ = write!(
                    o,
                    r#"<div class="gl-row-menu" role="menu" aria-label="Profile actions"><button type="button" role="menuitem" data-action="edit" data-id="{}">{} Settings</button><button type="button" role="menuitem" data-action="pin-profile" data-id="{}">{} Pin / Unpin</button><button type="button" role="menuitem" data-action="open-tab-for-profile" data-id="{}|overview">{} Folders</button><button type="button" role="menuitem" data-action="clone" data-id="{}">{} Clone</button><button type="button" role="menuitem" data-action="open-tab-for-profile" data-id="{}|cookies">{} Cookies</button><button type="button" role="menuitem" data-action="audit-profile" data-id="{}">{} Audit</button>{ip_item}<button type="button" role="menuitem" data-action="copy-profile-id" data-id="{}">{} Copy ID</button><button type="button" role="menuitem" class="danger" data-action="delete-profile" data-id="{}">{} Delete</button></div>"#,
                    escape(id),
                    icon_at("settings", 13),
                    escape(id),
                    icon_at("star", 13),
                    escape(id),
                    icon_at("folder", 13),
                    escape(id),
                    icon_at("clone", 13),
                    escape(id),
                    icon_at("cookie", 13),
                    escape(id),
                    icon_at("shield", 13),
                    escape(id),
                    icon_at("copy", 13),
                    escape(id),
                    icon_at("trash", 13),
                );
            }
            o.push_str("</div></div>");
            if let Some(result) = a.ip_checks.get(id) {
                o.push_str(&release::ip_readiness(result));
            }
            o.push_str("</td></tr>");
        }
        o.push_str("</tbody></table>");
        if filtered.len() > 100 {
            let pages = filtered.len().div_ceil(100);
            let _ = write!(
                o,
                r#"<div class="ps-pager">{}{}<span>Page {} of {pages} · {} profiles</span>{}{}</div>"#,
                button("page", "0", "« First", "ps-btn ghost sm", page == 0),
                button(
                    "page",
                    &page.saturating_sub(1).to_string(),
                    "‹ Prev",
                    "ps-btn ghost sm",
                    page == 0
                ),
                page + 1,
                filtered.len(),
                button(
                    "page",
                    &(page + 1).to_string(),
                    "Next ›",
                    "ps-btn ghost sm",
                    page + 1 >= pages
                ),
                button(
                    "page",
                    &(pages - 1).to_string(),
                    "Last »",
                    "ps-btn ghost sm",
                    page + 1 >= pages
                )
            );
        }
    }
    o.push_str("</div>");
    o
}
fn identicon(id: &str) -> String {
    let icon = Avatar::builder()
        .text(if id.is_empty() { "?" } else { id })
        .size(30)
        .padding(0.06)
        .colors(ColorOptions {
            hues: Vec::new(),
            saturation: 0.46,
            grayscale_saturation: 0.12,
            lightness: (0.44, 0.74),
            grayscale_lightness: (0.32, 0.62),
        })
        .build()
        .map(|avatar| avatar.to_svg())
        .unwrap_or_default();
    format!(
        r#"<span class="ps-identicon" style="width:30px;height:30px" aria-hidden="true">{icon}</span>"#
    )
}
pub fn summary(p: &Value) -> String {
    let issues = coherence(p);
    let score = 100usize.saturating_sub(issues.len() * 22);
    let built = owns_identity(s(p, "engine"));
    let mut o = String::with_capacity(3072);
    let _ = write!(
        o,
        r#"<aside class="ps-summary gl-profile-summary" aria-label="Profile summary"><div class="ps-summary-h"><span>Profile Summary</span></div><div class="gl-summary-card">"#
    );
    if built {
        o.push_str(r#"<div class="ps-summary-note">Camoufox builds its own Firefox fingerprint from a persisted seed, OS, language and proxy. Marked values are stored Manager settings that are not applied by Camoufox. The capability report explains each field's support.</div>"#);
    }
    o.push_str(r#"<dl class="ps-summary-list">"#);
    let proxy_text = if p["proxy"].is_object() {
        format!(
            "{} {}:{}",
            s(&p["proxy"], "type"),
            s(&p["proxy"], "host"),
            text(&p["proxy"]["port"])
        )
    } else {
        "Direct".into()
    };
    let browser_text = if built {
        "Firefox".into()
    } else {
        format!("Chrome {}", s(p, "browserVersion"))
    };
    let rows = [
        ("Profile name", text(&p["name"]), false),
        ("Folder", text(&p["folder"]), false),
        ("Engine", engine_label(s(p, "engine")).into(), false),
        ("Proxy", proxy_text, false),
        ("OS", text(&p["os"]), false),
        ("Browser", browser_text, false),
        ("User-Agent", text(&p["userAgent"]), true),
        ("Resolution", text(&p["screen"]), true),
        (
            "Languages",
            if strings(&p["ipBased"]).contains(&"languages".into()) {
                "based on ip".into()
            } else {
                text(&p["locale"])
            },
            false,
        ),
        (
            "Timezone",
            if strings(&p["ipBased"]).contains(&"timezone".into()) {
                "based on ip".into()
            } else {
                text(&p["timezone"])
            },
            true,
        ),
        (
            "Geolocation",
            if s(p, "geo").eq_ignore_ascii_case("block") {
                "block".into()
            } else if strings(&p["ipBased"]).contains(&"geolocation".into()) {
                format!("{} (based on ip)", s(p, "geo"))
            } else {
                text(&p["geo"])
            },
            true,
        ),
        ("WebRTC", text(&p["webrtc"]), true),
        ("Canvas", text(&p["canvas"]), true),
        (
            "Client Rects",
            p["clientRects"].as_str().unwrap_or("noise").into(),
            true,
        ),
        (
            "WebGL Image",
            p["webglImage"].as_str().unwrap_or("noise").into(),
            true,
        ),
        (
            "WebGL Vendor",
            if s(p, "_webglMetaMode").eq_ignore_ascii_case("real") || s(p, "webglVendor").is_empty()
            {
                "real".into()
            } else {
                text(&p["webglVendor"])
            },
            true,
        ),
        ("Audio Context", text(&p["audio"]), true),
        (
            "Fonts",
            if s(p, "fonts").eq_ignore_ascii_case("real") {
                "real".into()
            } else {
                let n = s(p, "fontList").lines().filter(|l| !l.is_empty()).count();
                format!(
                    "masked ({})",
                    if n == 0 {
                        "default".into()
                    } else {
                        n.to_string()
                    }
                )
            },
            true,
        ),
        (
            "Media devices",
            format!(
                "{}/{}/{}",
                number(p, "mediaVideo"),
                number(p, "mediaAudio"),
                p["mediaSpeakers"].as_u64().unwrap_or(1)
            ),
            true,
        ),
        (
            "CPU / RAM",
            format!(
                "{} threads · {} GB",
                number(p, "cores"),
                number(p, "memory")
            ),
            true,
        ),
        (
            "Do Not Track",
            if p["dnt"] == true { "on" } else { "off" }.into(),
            true,
        ),
    ];
    for (label, value, unforwarded) in rows {
        let _ = write!(
            o,
            r#"<div class="ps-summary-row"><dt>{label}</dt><dd title="{}">{}{}</dd></div>"#,
            escape(&value),
            if value.is_empty() {
                "—".into()
            } else {
                escape(&value)
            },
            if built && unforwarded {
                " · not applied by Camoufox"
            } else {
                ""
            }
        );
    }
    for (label, key) in [
        ("Extensions", "extensions"),
        ("Startup URLs", "startupUrls"),
        ("Bookmarks", "bookmarks"),
        ("Launch args", "launchArgs"),
    ] {
        let n = s(p, key).lines().filter(|l| !l.trim().is_empty()).count();
        let _ = write!(
            o,
            r#"<div class="ps-summary-row"><dt>{label}</dt><dd>{}</dd></div>"#,
            if n == 0 { "none".into() } else { n.to_string() }
        );
    }
    for (label, key) in [
        ("DNS", "dns"),
        ("Follows exit IP", "ipBased"),
        ("Cleared each launch", "clearOnStart"),
        ("Switched off", "switchedOff"),
    ] {
        let v = if p[key].is_array() {
            strings(&p[key]).join(", ")
        } else {
            text(&p[key])
        };
        let _ = write!(
            o,
            r#"<div class="ps-summary-row"><dt>{label}</dt><dd>{}</dd></div>"#,
            if v.is_empty() {
                "nothing".into()
            } else {
                escape(&v)
            }
        );
    }
    let _ = write!(
        o,
        r#"<div class="ps-summary-row"><dt>Fingerprint coherence</dt><dd class="ps-coh-score">{score}%</dd></div>"#
    );
    o.push_str("</dl>");
    if !issues.is_empty() {
        let _ = write!(
            o,
            r#"<div class="ps-summary-iss ps-coh-iss">{} contradiction(s): {}</div>"#,
            issues.len(),
            escape(&issues.join(" · "))
        );
    }
    o.push_str("</div></aside>");
    o
}
