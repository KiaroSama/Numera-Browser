//! Authentic GoLogin 4.61.0 modals: Languages (563), Fonts (214), Column Settings (4 groups),
//! Add Custom Proxy (HTTP/SOCKS5/SOCKS4), and Bulk Edit modals.
use crate::{catalogs, render::*};
use serde_json::{Value, json};
use std::fmt::Write;

pub fn handles(modal: &str) -> bool {
    matches!(
        modal,
        "languages"
            | "fonts"
            | "columns"
            | "add-custom-proxy"
            | "bulk-folder"
            | "bulk-tags"
            | "bulk-extensions"
            | "bulk-bookmarks"
            | "bulk-rename"
    )
}

pub fn render(a: &App) -> String {
    match a.modal.as_str() {
        "languages" => languages_modal(a),
        "fonts" => fonts_modal(a),
        "columns" => columns_modal(a),
        "add-custom-proxy" => add_custom_proxy_modal(a),
        "bulk-folder" => bulk_field_modal(
            a,
            "Move selected profiles to folder",
            "folder",
            "Folder name",
            "Leave blank for no folder",
        ),
        "bulk-tags" => bulk_field_modal(
            a,
            "Edit tags for selected profiles",
            "tags",
            "Tags (comma separated)",
            "client-a, priority",
        ),
        "bulk-extensions" => bulk_textarea_modal(
            a,
            "Edit extensions for selected profiles",
            "extensions",
            "Unpacked extension folders (one per line)",
            "C:\\ext\\ublock",
        ),
        "bulk-bookmarks" => bulk_textarea_modal(
            a,
            "Edit bookmarks for selected profiles",
            "bookmarks",
            "Bookmarks (one per line: Folder::Name::URL or Name | URL)",
            "Docs::Guide::https://example.org",
        ),
        "bulk-rename" => bulk_field_modal(
            a,
            "Rename selected profiles",
            "prefix",
            "Name prefix",
            "profile ",
        ),
        _ => String::new(),
    }
}

fn wrap_modal(title: &str, wide: bool, body: &str, foot: &str, busy: bool) -> String {
    let cls = if wide {
        "ps-modal ps-pop gl-modal-wide"
    } else {
        "ps-modal ps-pop gl-modal-md"
    };
    format!(
        r#"<div class="ps-overlay center"><div class="{cls}" role="dialog" aria-modal="true" aria-labelledby="ps-modal-title"><div class="ps-drawer-h"><h2 id="ps-modal-title" class="ps-drawer-title">{}</h2>{}</div><div style="padding:18px 20px;max-height:70vh;overflow:auto">{body}</div><div class="ps-drawer-foot">{foot}</div></div></div>"#,
        escape(title),
        button("close-modal", "", &icon("x"), "ps-x", busy)
    )
}

fn languages_modal(a: &App) -> String {
    let selected: Vec<String> = a.form["langSelected"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let query = s(&a.form, "langQuery");
    let based_on_ip = a.form["langBasedOnIp"] == true;
    let header = if based_on_ip {
        "Automatic (follows exit IP)".into()
    } else {
        catalogs::format_accept_language(&selected)
    };
    let matches = catalogs::search_languages(query);
    let mut body = format!(
        r#"<div class="gl-lang-top"><div class="gl-lang-header-preview"><strong>Accept-Language header:</strong>{}</div>{}</div>"#,
        escape(&header),
        toggle("lang-modal-ip", "", "Based on IP", based_on_ip, false)
    );
    body.push_str(r#"<div class="gl-lang-grid"><div class="gl-lang-col">"#);
    body.push_str(&format!(
        r#"<input class="ps-in" type="search" data-scope="form" data-field="langQuery" placeholder="Search {} languages…" value="{}" aria-label="Search languages">"#,
        catalogs::languages().len(),
        escape(query)
    ));
    body.push_str(r#"<div class="gl-lang-list" role="listbox" aria-label="Available languages">"#);
    for entry in matches.iter().take(200) {
        let checked = selected.iter().any(|c| c == &entry.code);
        let mark = if checked { "✓" } else { "" };
        let _ = write!(
            body,
            r#"<button type="button" role="option" aria-selected="{checked}" class="gl-check-row{}" data-action="lang-toggle" data-id="{}"><span class="gl-check-box" aria-hidden="true">{mark}</span><span>{} ({})</span></button>"#,
            if checked { " checked" } else { "" },
            escape(&entry.code),
            escape(&entry.label),
            escape(&entry.code)
        );
    }
    if matches.len() > 200 {
        let _ = write!(
            body,
            r#"<p class="gl-fonts-more">Showing first 200 of {} matches. Refine search to narrow.</p>"#,
            matches.len()
        );
    }
    let _ = write!(
        body,
        r#"</div></div><div class="gl-lang-col"><span class="ps-flabel">Priority order ({})</span><div class="gl-prio-list">"#,
        selected.len()
    );
    for (idx, code) in selected.iter().enumerate() {
        let label = catalogs::languages()
            .iter()
            .find(|l| l.code == *code)
            .map(|l| format!("{} ({})", l.label, l.code))
            .unwrap_or_else(|| code.clone());
        let up_dis = if idx == 0 { " disabled" } else { "" };
        let down_dis = if idx + 1 >= selected.len() {
            " disabled"
        } else {
            ""
        };
        let _ = write!(
            body,
            r#"<div class="gl-prio-item"><span class="gl-prio-label" title="{}">{}</span><button type="button" class="gl-prio-btn" data-action="lang-up" data-id="{idx}" aria-label="Move up"{up_dis}>↑</button><button type="button" class="gl-prio-btn" data-action="lang-down" data-id="{idx}" aria-label="Move down"{down_dis}>↓</button><button type="button" class="gl-prio-btn" data-action="lang-remove" data-id="{idx}" aria-label="Remove">×</button></div>"#,
            escape(&label),
            escape(&label)
        );
    }
    if selected.is_empty() {
        body.push_str(r#"<p class="ps-hint">Select at least one language from the left list.</p>"#);
    }
    body.push_str("</div></div></div>");
    let foot = format!(
        "{}{}",
        button("close-modal", "", "Cancel", "ps-btn ghost", a.busy),
        button("lang-save", "", "Save", "ps-btn primary", a.busy)
    );
    wrap_modal("Languages", true, &body, &foot, a.busy)
}

fn fonts_modal(a: &App) -> String {
    let selected: Vec<String> = a.form["fontSelected"]
        .as_array()
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let query = s(&a.form, "fontQuery");
    let matches = catalogs::search_fonts(query);
    let mut body = format!(
        r#"<div class="gl-font-toolbar"><input class="ps-in" style="flex:1" type="search" data-scope="form" data-field="fontQuery" placeholder="Search {} fonts…" value="{}" aria-label="Search fonts"><div class="gl-font-actions"><span class="ps-pill">{} selected</span>{}{}</div></div>"#,
        catalogs::fonts().len(),
        escape(query),
        selected.len(),
        button(
            "font-select-all",
            "",
            "Select all",
            "ps-btn ghost sm",
            false
        ),
        button("font-reset", "", "OS defaults", "ps-btn ghost sm", false),
    );
    body.push_str(r#"<div class="gl-font-list" role="listbox" aria-label="Available fonts">"#);
    for font in &matches {
        let checked = selected.iter().any(|f| f == font);
        let mark = if checked { "✓" } else { "" };
        let _ = write!(
            body,
            r#"<button type="button" role="option" aria-selected="{checked}" class="gl-check-row{}" data-action="font-toggle" data-id="{}"><span class="gl-check-box" aria-hidden="true">{mark}</span><span>{}</span></button>"#,
            if checked { " checked" } else { "" },
            escape(font),
            escape(font)
        );
    }
    body.push_str("</div>");
    let foot = format!(
        "{}{}",
        button("close-modal", "", "Cancel", "ps-btn ghost", a.busy),
        button("font-save", "", "Save", "ps-btn primary", a.busy)
    );
    wrap_modal("Fonts", false, &body, &foot, a.busy)
}

fn columns_modal(a: &App) -> String {
    let mut body = String::from(
        r#"<p class="ps-hint" style="margin-top:0">Toggle which columns appear in the Profiles table.</p>"#,
    );
    for (group_name, cols) in catalogs::COLUMN_GROUPS {
        let _ = write!(
            body,
            r#"<div class="gl-modal-col-group"><h3 class="gl-modal-col-group-h">{group_name}</h3>"#
        );
        for (col_id, label) in cols {
            let on = a.profile_columns.iter().any(|c| c == col_id);
            let eye = if on { "Visible" } else { "Hidden" };
            let _ = write!(
                body,
                r#"<button type="button" class="gl-modal-col-row{}" data-action="toggle-column" data-id="{col_id}" aria-pressed="{on}"><span>{label}</span><span class="gl-col-eye">{eye}</span></button>"#,
                if on { " on" } else { "" }
            );
        }
        body.push_str("</div>");
    }
    let foot = format!(
        "{}{}",
        button(
            "reset-columns",
            "",
            "Restore defaults",
            "ps-btn ghost",
            false
        ),
        button("close-modal", "", "Done", "ps-btn primary", false)
    );
    wrap_modal("Column Settings", false, &body, &foot, false)
}

fn add_custom_proxy_modal(a: &App) -> String {
    let ptype = if s(&a.form, "cpType").is_empty() {
        "HTTP"
    } else {
        s(&a.form, "cpType")
    };
    let mut body = String::from(
        r#"<div class="gl-custom-proxy-types" role="group" aria-label="Proxy protocol">"#,
    );
    for (val, label) in [
        ("HTTP", "HTTP"),
        ("SOCKS5", "SOCKS 5"),
        ("SOCKS4", "SOCKS 4"),
    ] {
        let on = ptype.eq_ignore_ascii_case(val);
        let _ = write!(
            body,
            r#"<button type="button" class="gl-custom-proxy-pill{}" data-action="custom-proxy-type" data-id="{val}" aria-pressed="{on}">{label}</button>"#,
            if on { " on" } else { "" }
        );
    }
    body.push_str(
        r#"<span style="flex:1"></span><button type="button" class="ps-btn ghost sm" data-action="open-import-proxies">Import</button></div>"#,
    );
    body.push_str(&input(
        "form",
        "cpName",
        "Name",
        &a.form["cpName"],
        "text",
        "Type name…",
    ));
    body.push_str(&input(
        "form",
        "cpHostPort",
        "Host : Port",
        &a.form["cpHostPort"],
        "text",
        "192.0.2.1:8080",
    ));
    body.push_str(&row(input(
        "form",
        "cpUser",
        "Login",
        &a.form["cpUser"],
        "text",
        "user",
    ) + &input(
        "form",
        "cpPass",
        "Password",
        &a.form["cpPass"],
        "password",
        "password",
    )));
    body.push_str(&input(
        "form",
        "cpChangeIp",
        "Change IP URL",
        &a.form["cpChangeIp"],
        "text",
        "https://example.invalid/rotate",
    ));
    let foot = format!(
        "{}{}",
        button("close-modal", "", "Cancel", "ps-btn ghost", a.busy),
        button(
            "custom-proxy-save",
            "",
            "+ Add proxy",
            "ps-btn primary",
            a.busy || s(&a.form, "cpHostPort").trim().is_empty()
        )
    );
    wrap_modal("Add custom proxy", false, &body, &foot, a.busy)
}

fn bulk_field_modal(a: &App, title: &str, field: &str, label: &str, placeholder: &str) -> String {
    let body = format!(
        r#"<p class="ps-hint" style="margin-top:0">Applies to {} selected profiles.</p>{}"#,
        a.selected.len(),
        input("form", field, label, &a.form[field], "text", placeholder)
    );
    let foot = format!(
        "{}{}",
        button("close-modal", "", "Cancel", "ps-btn ghost", a.busy),
        button(
            "bulk-apply",
            field,
            "Apply",
            "ps-btn primary",
            a.busy || a.selected.is_empty()
        )
    );
    wrap_modal(title, false, &body, &foot, a.busy)
}

fn bulk_textarea_modal(
    a: &App,
    title: &str,
    field: &str,
    label: &str,
    placeholder: &str,
) -> String {
    let body = format!(
        r#"<p class="ps-hint" style="margin-top:0">Applies to {} selected profiles.</p>{}"#,
        a.selected.len(),
        textarea(
            "form",
            field,
            label,
            &json!(s(&a.form, field)),
            6,
            placeholder
        )
    );
    let foot = format!(
        "{}{}",
        button("close-modal", "", "Cancel", "ps-btn ghost", a.busy),
        button(
            "bulk-apply",
            field,
            "Apply",
            "ps-btn primary",
            a.busy || a.selected.is_empty()
        )
    );
    wrap_modal(title, false, &body, &foot, a.busy)
}

pub fn row_action_cluster(
    id: &str,
    pname: &str,
    running: bool,
    busy: bool,
    menu_open: bool,
    live: bool,
) -> String {
    let eid = escape(id);
    let epn = escape(pname);
    let run_label = if running { "Stop" } else { "Run" };
    let mut o = format!(
        r#"<div class="gl-name-actions"><button type="button" class="gl-inline-settings" data-action="drawer" data-id="{eid}" aria-label="Quick settings for {epn}" title="Open quick profile settings">Settings {}</button><button type="button" class="gl-run-btn{}" data-action="run" data-id="{eid}" aria-label="{run_label} {epn}" {}>{run_label}</button><div class="gl-row-menu-wrap"><button type="button" class="gl-icon-btn" data-action="row-menu" data-id="{eid}" aria-label="More actions for {epn}" aria-expanded="{menu_open}" title="More actions">{}</button>"#,
        icon_at("chevron-right", 12),
        if running { " stop" } else { "" },
        if busy { "disabled" } else { "" },
        icon_at("more", 15),
    );
    if menu_open {
        let ip_item = if live {
            format!(
                r#"<button type="button" role="menuitem" data-action="profile-ip-check" data-id="{eid}">{} Check IP</button>"#,
                icon_at("search", 13)
            )
        } else {
            String::new()
        };
        let _ = write!(
            o,
            r#"<div class="gl-row-menu" role="menu" aria-label="Profile actions"><button type="button" role="menuitem" data-action="edit" data-id="{eid}">{} Settings</button><button type="button" role="menuitem" data-action="open-tab-for-profile" data-id="{eid}|overview">{} Folders</button><button type="button" role="menuitem" data-action="clone" data-id="{eid}">{} Clone</button><hr class="gl-row-menu-sep"><button type="button" role="menuitem" data-action="open-tab-for-profile" data-id="{eid}|cookies">{} Cookies</button><button type="button" role="menuitem" data-action="audit-profile" data-id="{eid}">{} Audit</button>{ip_item}<hr class="gl-row-menu-sep"><button type="button" role="menuitem" data-action="copy-profile-id" data-id="{eid}">{} Copy ID</button><button type="button" role="menuitem" data-action="pin-profile" data-id="{eid}">{} Pin / Unpin</button><hr class="gl-row-menu-sep"><button type="button" role="menuitem" class="danger" data-action="delete-profile" data-id="{eid}">{} Delete</button></div>"#,
            icon_at("settings", 13),
            icon_at("folder", 13),
            icon_at("clone", 13),
            icon_at("cookie", 13),
            icon_at("shield", 13),
            icon_at("copy", 13),
            icon_at("star", 13),
            icon_at("trash", 13),
        );
    }
    o.push_str("</div></div>");
    o
}

pub fn extra_col_headers(cols: &[String]) -> String {
    let mut o = String::new();
    for (id, label) in [
        ("proxyType", "Proxy Type"),
        ("proxyPort", "Proxy Port"),
        ("proxyUser", "Proxy Username"),
        ("tags", "Tags"),
        ("folders", "Folder"),
        ("os", "OS"),
        ("browserVersion", "Browser"),
        ("lastUpdate", "Last Update"),
        ("created", "Created"),
    ] {
        if cols.iter().any(|c| c == id) {
            let _ = write!(o, r#"<th scope="col" class="gl-col-opt">{label}</th>"#);
        }
    }
    o
}

pub fn extra_col_cells(cols: &[String], p: &Value) -> String {
    let mut o = String::new();
    let proxy = &p["proxy"];
    fn dash(val: &str) -> &str {
        if val.is_empty() { "—" } else { val }
    }
    if cols.iter().any(|c| c == "proxyType") {
        let label = if proxy.is_object() {
            let ty = s(proxy, "type").to_ascii_lowercase();
            let co = s(proxy, "country");
            if co.is_empty() {
                ty
            } else {
                format!("{ty} · {co}")
            }
        } else {
            "Direct".into()
        };
        let _ = write!(o, r#"<td class="gl-col-opt">{}</td>"#, escape(&label));
    }
    if cols.iter().any(|c| c == "proxyPort") {
        let port = s(proxy, "port");
        let _ = write!(
            o,
            r#"<td class="gl-col-opt ps-mono dim">{}</td>"#,
            escape(dash(port))
        );
    }
    if cols.iter().any(|c| c == "proxyUser") {
        let user = s(proxy, "user");
        let _ = write!(
            o,
            r#"<td class="gl-col-opt ps-mono dim">{}</td>"#,
            escape(dash(user))
        );
    }
    if cols.iter().any(|c| c == "tags") {
        let tags = strings(&p["tags"]).join(", ");
        let _ = write!(o, r#"<td class="gl-col-opt">{}</td>"#, escape(dash(&tags)));
    }
    if cols.iter().any(|c| c == "folders") {
        let folder = s(p, "folder");
        let _ = write!(o, r#"<td class="gl-col-opt">{}</td>"#, escape(dash(folder)));
    }
    if cols.iter().any(|c| c == "os") {
        let _ = write!(
            o,
            r#"<td class="gl-col-opt">{}</td>"#,
            escape(dash(s(p, "os")))
        );
    }
    if cols.iter().any(|c| c == "browserVersion") {
        let _ = write!(
            o,
            r#"<td class="gl-col-opt ps-mono dim">{}</td>"#,
            escape(dash(s(p, "browserVersion")))
        );
    }
    if cols.iter().any(|c| c == "lastUpdate") {
        let raw = s(p, "updatedAt");
        let val = if raw.is_empty() {
            s(p, "lastUpdate")
        } else {
            raw
        };
        let _ = write!(
            o,
            r#"<td class="gl-col-opt ps-mono dim">{}</td>"#,
            escape(dash(val))
        );
    }
    if cols.iter().any(|c| c == "created") {
        let raw = s(p, "createdAt");
        let val = if raw.is_empty() { s(p, "created") } else { raw };
        let _ = write!(
            o,
            r#"<td class="gl-col-opt ps-mono dim">{}</td>"#,
            escape(dash(val))
        );
    }
    o
}
