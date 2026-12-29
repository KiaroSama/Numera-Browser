use crate::model::*;
use serde_json::{Value, json};
use std::fmt::Write;

pub fn escape(v: &str) -> String {
    v.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
fn e(v: &Value) -> String {
    escape(&text(v))
}
pub fn icon(name: &str) -> String {
    icon_at(name, 16)
}
fn icon_at(name: &str, size: u8) -> String {
    let path = match name {
        "profiles" => {
            "M4 6a2 2 0 0 1 2-2h12a2 2 0 0 1 2 2v12a2 2 0 0 1-2 2H6a2 2 0 0 1-2-2V6ZM4 10h16M9 4v16"
        }
        "health" => "M3 12h4l2.5-7 5 14 2.5-7H21",
        "engines" => "M4 4h6v6H4zM14 4h6v6h-6zM4 14h6v6H4zM14 14h6v6h-6z",
        "extensions" => {
            "M19 13h-2a2 2 0 1 1 0-4h2V6a1 1 0 0 0-1-1h-3V4a2 2 0 1 0-4 0v1H7a1 1 0 0 0-1 1v3H5a2 2 0 1 0 0 4h1v4a1 1 0 0 0 1 1h3v-1a2 2 0 1 1 4 0v1h4a1 1 0 0 0 1-1v-4z"
        }
        "folders" => "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7Z",
        "folder-tree" => {
            "M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7Z"
        }
        "boxes" => "m12 3 8 4.5v9L12 21l-8-4.5v-9L12 3Zm0 9 8-4.5M12 12v9M12 12 4 7.5",
        "server" => "M4 4h16v6H4zM4 14h16v6H4zM8 7h.01M8 17h.01",
        "automation" => "m13 2-8 11h6l-1 9 8-11h-6l1-9Z",
        "workflows" => "M4 4h5v5H4zM15 15h5v5h-5zM6.5 9v8.5H15M9 6.5h6a2.5 2.5 0 0 1 2.5 2.5V15",
        "partial" => "M12 4a8 8 0 1 1 0 16 8 8 0 0 1 0-16m-4 8h8",
        "clock" => "M12 4a8 8 0 1 1 0 16 8 8 0 0 1 0-16v5l3 2.5",
        "question" | "help" => {
            "M12 3a9 9 0 1 1 0 18 9 9 0 0 1 0-18m-2.5 6a2.5 2.5 0 1 1 3.5 2.3c-.6.3-1 .8-1 1.7m0 3h.01"
        }
        "settings" => {
            "M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6Zm7.4 4a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V19.5a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H4.5a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H11a1.65 1.65 0 0 0 1-1.51V4.5a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V11c.26.6.77 1.02 1.51 1h.09a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1Z"
        }
        "plus" => "M12 5v14M5 12h14",
        "x" => "m6 6 12 12M6 18 18 6",
        "edit" => "m15 5 4 4M4 20l4-1L20 7a2.8 2.8 0 0 0-4-4L4 15v5Z",
        "clone" => "M9 9h11v11H9zM5 15H4V4h11v1",
        "delete" => "M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v6M14 11v6",
        "run" => "m8 5 11 7-11 7V5Z",
        "stop" => "M6 6h12v12H6z",
        "check" => "m5 12 4 4L19 6",
        "shield" => "M12 3 4 6v6c0 5 8 9 8 9s8-4 8-9V6l-8-3Zm-3.5 9 2.5 2.5 5-5",
        "search" => "M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14Zm5 12 4.5 4.5",
        "command" => "M8 5a3 3 0 1 0-3 3h14a3 3 0 1 0-3-3v14a3 3 0 1 0 3-3H5a3 3 0 1 0 3 3z",
        "download" => "M12 4v11m-4.5-4.5L12 15l4.5-4.5M4 19h16",
        "filter" => "M4 5h16l-6.5 7.5V19l-3-1.5v-5L4 5Z",
        "theme" => {
            "M12 3v2m0 14v2M3 12h2m14 0h2M5.6 5.6l1.4 1.4m10 10 1.4 1.4M5.6 18.4l1.4-1.4m10-10 1.4-1.4M12 8a4 4 0 1 0 0 8 4 4 0 0 0 0-8Z"
        }
        "moon" => "M20.5 13.5A8.5 8.5 0 0 1 10.5 3.5 8.5 8.5 0 1 0 20.5 13.5Z",
        "wifi" => {
            "M3 9a15 15 0 0 1 18 0M6 12.8a10.5 10.5 0 0 1 12 0m-9 3.6a5.5 5.5 0 0 1 6 0M12 20h.01"
        }
        "wifi-off" => {
            "m3 3 18 18M2 9a16 16 0 0 1 2-1.4m4-1.7A16 16 0 0 1 22 9M5 13a11 11 0 0 1 3.1-1.6m8-.4A11 11 0 0 1 19 13M8 17a6 6 0 0 1 6.5-1M12 20h.01"
        }
        "refresh" => "M20 8a8 8 0 1 0 0 8M20 3v5h-5",
        "key" => "M8 3a5 5 0 1 0 0 10 5 5 0 0 0 0-10Zm4 9 8 8m-3-3 3-3",
        "proxies" => {
            "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18ZM3 12h18M12 3c-4 5-4 13 0 18 4-5 4-13 0-18Z"
        }
        "panel-left" => {
            "M4 5h16a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1ZM9 5v14"
        }
        "arrow-left" => "M19 12H5m6-6-6 6 6 6",
        "chevron-down" => "m6 9 6 6 6-6",
        "chevron-right" => "m9 6 6 6-6 6",
        "more" => "M5 12h.01M12 12h.01M19 12h.01",
        "columns" => "M4 5h16v14H4zM9 5v14M15 5v14",
        "warning" => "M12 3 2.5 20h19L12 3Zm0 6v5m0 3h.01",
        "info" => "M12 21a9 9 0 1 0 0-18 9 9 0 0 0 0 18Zm0-5v-4m0-3h.01",
        "copy" => "M9 9h11v11H9zM5 15H4a1 1 0 0 1-1-1V4a1 1 0 0 1 1-1h10a1 1 0 0 1 1 1v1",
        "trash" => "M4 7h16M10 11v6M14 11v6M5 7l1 12a2 2 0 0 0 2 2h8a2 2 0 0 0 2-2l1-12M9 7V4h6v3",
        "eye" => {
            "M2 12s3.5-7 10-7 10 7 10 7-3.5 7-10 7S2 12 2 12Zm10 3a3 3 0 1 0 0-6 3 3 0 0 0 0 6Z"
        }
        "eye-off" => {
            "m3 3 18 18M10.6 10.6a2 2 0 0 0 2.8 2.8M9.9 5.1A10.9 10.9 0 0 1 12 5c6.5 0 10 7 10 7a16.8 16.8 0 0 1-3.1 4.1M6.6 6.6A17 17 0 0 0 2 12s3.5 7 10 7a9.7 9.7 0 0 0 4.6-1.1"
        }
        "clipboard" => {
            "M9 4h6v3H9zM7 5H6a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7a2 2 0 0 0-2-2h-1"
        }
        "cookie" => {
            "M12 3a9 9 0 1 0 9 9 3 3 0 0 1-3-3 3 3 0 0 1-3-3 3 3 0 0 1-3-3Zm-3 8h.01M10 16h.01M15 14h.01"
        }
        "win-min" => "M6 12h12",
        "win-max" => "M6 6h12v12H6z",
        "win-close" => "m7 7 10 10M7 17 17 7",
        _ => "M4 6h16v12H4zM8 10h8M8 14h5",
    };
    format!(
        r#"<svg width="{size}" height="{size}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="{path}"/></svg>"#
    )
}
pub fn button(action: &str, id: &str, label: &str, class: &str, disabled: bool) -> String {
    let accessible = match action {
        "commands" => "Command palette (⌘K / Ctrl-K)",
        "theme" if label.starts_with("<svg") => "Switch theme",
        "close-editor" if label.starts_with("<svg") => "Close editor",
        "close-modal" if label.starts_with("<svg") => "Close dialog",
        "clear-message" => "Dismiss notification",
        _ => "",
    };
    format!(
        r#"<button type="button" class="{}" data-action="{}" data-id="{}" {} {}>{}</button>"#,
        escape(class),
        escape(action),
        escape(id),
        if disabled { "disabled" } else { "" },
        if accessible.is_empty() {
            String::new()
        } else {
            format!(
                "title=\"{}\" aria-label=\"{}\"",
                escape(accessible),
                escape(accessible)
            )
        },
        label
    )
}
fn btn(action: &str, id: &str, label: &str) -> String {
    button(action, id, &escape(label), "ps-btn ghost sm", false)
}
fn primary(action: &str, label: &str, disabled: bool) -> String {
    button(action, "", &escape(label), "ps-btn primary", disabled)
}
fn action_labeled(
    action: &str,
    id: &str,
    title: &str,
    aria_label: &str,
    ic: &str,
    disabled: bool,
) -> String {
    let class = if title == "Launch" || action.starts_with("health-") || action == "test-proxy" {
        "run"
    } else if title == "Stop" {
        "stop"
    } else if title == "Delete" || title == "Revoke" {
        "del"
    } else {
        ""
    };
    format!(
        r#"<button type="button" class="{class}" data-action="{action}" data-id="{}" title="{}" aria-label="{}" {}>{}</button>"#,
        escape(id),
        escape(title),
        escape(aria_label),
        if disabled { "disabled" } else { "" },
        icon_at(ic, 13)
    )
}
fn action(action: &str, id: &str, title: &str, ic: &str, disabled: bool) -> String {
    action_labeled(action, id, title, title, ic, disabled)
}
pub fn input(
    scope: &str,
    key: &str,
    label: &str,
    value: &Value,
    kind: &str,
    placeholder: &str,
) -> String {
    let id = format!("{scope}-{}", key.replace('.', "-"));
    format!(
        r#"<div class="ps-field"><label class="ps-flabel" for="{id}">{}</label><input id="{id}" class="ps-in {}" type="{}" data-scope="{scope}" data-field="{key}" value="{}" placeholder="{}"></div>"#,
        escape(label),
        if kind == "password" { "mono" } else { "" },
        kind,
        e(value),
        escape(placeholder)
    )
}
pub fn input_with_name(
    scope: &str,
    key: &str,
    label: &str,
    value: &Value,
    kind: &str,
    placeholder: &str,
    own_name: &str,
) -> String {
    input(scope, key, label, value, kind, placeholder).replacen(
        "<input ",
        &format!("<input aria-label=\"{}\" ", escape(own_name)),
        1,
    )
}
pub fn textarea(
    scope: &str,
    key: &str,
    label: &str,
    value: &Value,
    rows: u8,
    placeholder: &str,
) -> String {
    let id = format!("{scope}-{}", key.replace('.', "-"));
    format!(
        r#"<div class="ps-field"><label class="ps-flabel" for="{id}">{}</label><textarea id="{id}" class="ps-in" data-scope="{scope}" data-field="{key}" rows="{rows}" placeholder="{}">{}</textarea></div>"#,
        escape(label),
        escape(placeholder),
        e(value)
    )
}
pub fn select(
    scope: &str,
    key: &str,
    label: &str,
    value: &Value,
    options: Vec<(String, String)>,
    disabled: bool,
) -> String {
    let id = format!("{scope}-{}", key.replace('.', "-"));
    let mut out = format!(
        r#"<div class="ps-field"><label class="ps-flabel" for="{id}">{}</label><select id="{id}" class="ps-in" data-scope="{scope}" data-field="{key}" {}>"#,
        escape(label),
        if disabled { "disabled" } else { "" }
    );
    for (v, l) in options {
        let _ = write!(
            out,
            r#"<option value="{}" {}>{}</option>"#,
            escape(&v),
            if text(value) == v { "selected" } else { "" },
            escape(&l)
        );
    }
    out.push_str("</select></div>");
    out
}
fn opts(values: &[&str]) -> Vec<(String, String)> {
    values
        .iter()
        .map(|v| (v.to_string(), v.to_string()))
        .collect()
}
fn current_options(current: &Value, options: Vec<(String, String)>) -> Vec<(String, String)> {
    let value = text(current);
    let mut result = vec![(value.clone(), value)];
    for (v, l) in options {
        if !result.iter().any(|(have, _)| have == &v) {
            result.push((v, l));
        }
    }
    result
}
fn engine_opts(empty: &str) -> Vec<(String, String)> {
    std::iter::once((String::new(), empty.into()))
        .chain(ENGINES.iter().map(|(v, l)| (v.to_string(), l.to_string())))
        .collect()
}
fn section(name: &str) -> String {
    format!(
        r#"<div class="ps-seclabel"><span>{}</span><div class="ps-secline"></div></div>"#,
        escape(name)
    )
}
fn hint(text: &str) -> String {
    format!(r#"<div class="ps-hint">{}</div>"#, escape(text))
}
fn head(title: &str, sub: &str) -> String {
    format!(
        r#"<div class="ps-view-head"><div><h1 class="ps-view-title">{}</h1><p class="ps-view-sub">{}</p></div></div>"#,
        escape(title),
        escape(sub)
    )
}
fn subhead(title: &str, sub: &str) -> String {
    format!(
        r#"<div class="ps-view-head"><div><h2 class="ps-view-title">{}</h2><p class="ps-view-sub">{}</p></div></div>"#,
        escape(title),
        escape(sub)
    )
}
fn seg(scope: &str, key: &str, label: &str, value: &str, options: &[&str]) -> String {
    let mut out = format!(
        r#"<div class="ps-field" role="group" aria-label="{}"><span class="ps-flabel">{}</span><div class="ps-seg wrap">"#,
        escape(label),
        escape(label)
    );
    for opt in options {
        out.push_str(&button(
            "pick",
            &format!("{scope}|{key}|{opt}"),
            &escape(opt),
            if value == *opt { "on" } else { "" },
            false,
        ));
    }
    out.push_str("</div></div>");
    out
}
fn toggle(action: &str, id: &str, label: &str, on: bool, disabled: bool) -> String {
    let text = if label.is_empty() {
        String::new()
    } else {
        format!(r#"<span class="ps-toggle-label">{}</span>"#, escape(label))
    };
    button(
        action,
        id,
        &format!(
            r#"<span class="ps-toggle-track" aria-hidden="true"><span class="ps-toggle-thumb"></span></span>{text}"#
        ),
        if on { "ps-toggle on" } else { "ps-toggle" },
        disabled,
    )
    .replacen(
        "<button ",
        &format!(r#"<button role="switch" aria-checked="{on}" "#),
        1,
    )
}
fn row(content: String) -> String {
    format!(r#"<div class="ps-row">{content}</div>"#)
}
pub fn app(a: &App) -> String {
    if a.mode == "startup-error" {
        let recovery = if a.startup_reconnect {
            format!(
                r#"<button type="button" id="retry-startup" class="ps-btn ghost" data-action="retry-startup" {}>{}</button>"#,
                if a.busy { "disabled" } else { "" },
                if a.busy { "Connecting…" } else { "Try again" }
            )
        } else {
            "<p>Fix the startup issue shown above, then close Numera Browser and open it again to start the engine.</p>".into()
        };
        return format!(
            r#"<div class="ps-root"><div class="ps-locked"><div class="ps-locked-card"><h1>The Numera engine did not start.</h1><pre class="ps-code" role="alert">{}</pre>{recovery}</div></div></div>"#,
            escape(&a.auth_error)
        );
    }
    if a.mode == "locked" {
        return locked(a);
    }
    let editor_error = a.editor.as_ref().is_some_and(|ed| !ed.draft.is_object());
    let inert = if editor_error { " inert" } else { "" };
    let page_title = if a.editor.as_ref().is_some_and(|ed| ed.draft["_new"] == true) {
        r#"<button type="button" class="gl-tb-crumb" data-action="close-editor">All profiles</button><span class="gl-tb-sep" aria-hidden="true">›</span><span class="gl-tb-page">New Browser Profile</span>"#.into()
    } else if a.editor.is_some() {
        r#"<button type="button" class="gl-tb-crumb" data-action="close-editor">All profiles</button><span class="gl-tb-sep" aria-hidden="true">›</span><span class="gl-tb-page">Edit Browser Profile</span>"#.into()
    } else {
        let lbl = match a.view.as_str() {
            "profiles" => "All profiles",
            "proxies" => "Proxies",
            "extensions" => "Extensions",
            "engines" => "Engines & Scrapling",
            "automation" => "Automation",
            "workflows" => "Workflows",
            "folders" => "Folders",
            "health" => "Health",
            "settings" => "Settings",
            "help" => "Help & Donate",
            _ => "Workspace",
        };
        format!(r#"<span class="gl-tb-page">{lbl}</span>"#)
    };
    let collapsed_cls = if a.sidebar_collapsed {
        " gl-collapsed"
    } else {
        ""
    };
    let mut o = String::with_capacity(12288);
    let _ = write!(
        o,
        r##"<div class="ps-root"><a class="ps-skip-link" href="#main-content">Skip to main content</a><header class="gl-titlebar" data-window-drag="true" aria-label="Window title bar"><div class="gl-tb-left"><button type="button" class="gl-tb-btn" data-action="toggle-sidebar" aria-label="Toggle sidebar" title="Toggle sidebar">{}</button></div><div class="gl-tb-center" data-window-drag="true"><span>Numera Browser</span><span class="gl-tb-sep" aria-hidden="true">›</span>{page_title}</div><div class="gl-tb-right"><button type="button" class="gl-tb-cmd" data-action="commands" aria-label="Command palette (Ctrl+K)" title="Command palette (Ctrl+K)">{}<kbd class="ps-kbd">Ctrl K</kbd></button><button type="button" class="gl-tb-btn" data-action="theme" aria-label="Switch theme" title="Switch theme">{}</button><button type="button" class="gl-tb-win" data-action="window-min" aria-label="Minimize window" title="Minimize">{}</button><button type="button" class="gl-tb-win" data-action="window-max" aria-label="Maximize or restore window" title="Maximize / Restore">{}</button><button type="button" class="gl-tb-win close" data-action="window-close" aria-label="Close window" title="Close">{}</button></div></header><div class="ps-shell{collapsed_cls}"{inert}><aside class="ps-side"><div class="ps-brand"><div class="ps-logo"><img src="/logo-512.png" alt="" width="24" height="24"></div><div class="ps-brand-text"><div class="ps-brand-name">Numera Browser</div></div></div><div class="gl-split-btn gl-side-add"><button type="button" class="ps-btn primary gl-add-btn" data-action="new" title="Add profile">{}<span class="gl-add-label">Add profile</span></button><button type="button" class="ps-btn primary gl-add-caret" data-action="add-menu" aria-label="More create options" aria-expanded="{}">{}</button>{}</div><nav class="ps-nav" aria-label="Primary navigation">"##,
        icon_at("panel-left", 15),
        icon_at("search", 13),
        icon_at(if a.theme == "light" { "moon" } else { "theme" }, 14),
        icon_at("win-min", 13),
        icon_at("win-max", 11),
        icon_at("win-close", 13),
        icon_at("plus", 14),
        a.add_menu_open,
        icon_at("chevron-down", 13),
        if a.add_menu_open {
            r#"<div class="gl-split-menu" role="menu"><button type="button" role="menuitem" data-action="new">New browser profile</button><button type="button" role="menuitem" data-action="quick-new">Quick profile</button><button type="button" role="menuitem" data-action="bulk">Bulk create profiles</button><button type="button" role="menuitem" data-action="import-profiles">Import profiles</button></div>"#
        } else {
            ""
        },
    );
    const PRIMARY_NAV: [(&str, &str); 6] = [
        ("profiles", "All profiles"),
        ("proxies", "Proxies"),
        ("extensions", "Extensions"),
        ("engines", "Engines & Scrapling"),
        ("automation", "Automation"),
        ("workflows", "Workflows"),
    ];
    for (key, label) in PRIMARY_NAV {
        let active = a.view == key;
        let _ = write!(
            o,
            r#"<button type="button" class="ps-navitem{}" title="{label}" data-action="nav" data-id="{key}"{}>{}<span class="gl-nav-label">{label}</span></button>"#,
            if active { " active" } else { "" },
            if active {
                r#" aria-current="page""#
            } else {
                ""
            },
            icon_at(key, 16)
        );
    }
    let _ = write!(
        o,
        r#"<button type="button" class="ps-navlink gl-api-nav" title="API &amp; MCP" data-action="nav-api">{}<span class="gl-nav-label">API &amp; MCP</span></button>"#,
        icon_at("key", 16)
    );
    o.push_str(r#"</nav><nav class="ps-folders" aria-label="Folders"><div class="ps-folders-h"><span style="flex:1">Folders</span>"#);
    o.push_str(&button(
        "nav",
        "folders",
        "Manage",
        "ps-folders-manage",
        false,
    ));
    o.push_str("</div>");
    for f in std::iter::once("All profiles".into()).chain(a.folders()) {
        let count = if f == "All profiles" {
            a.profiles.len()
        } else {
            a.profiles.iter().filter(|p| s(p, "folder") == f).count()
        };
        let _ = write!(
            o,
            r#"<button class="ps-folder{}" data-action="folder" data-id="{}" title="{}">{}<span class="gl-nav-label" style="flex:1;text-align:left">{}</span><span class="ps-count">{count}</span></button>"#,
            if a.folder == f && a.view == "profiles" {
                " active"
            } else {
                ""
            },
            escape(&f),
            escape(&f),
            icon_at("folder-tree", 13),
            escape(&f)
        );
    }
    o.push_str(r#"</nav><nav class="gl-side-util" aria-label="Utilities">"#);
    const UTIL_NAV: [(&str, &str); 4] = [
        ("folders", "Folders"),
        ("health", "Health"),
        ("settings", "Settings"),
        ("help", "Help & Donate"),
    ];
    for (key, label) in UTIL_NAV {
        let active = a.view == key;
        let _ = write!(
            o,
            r#"<button type="button" class="ps-navitem{}" title="{label}" data-action="nav" data-id="{key}"{}>{}<span class="gl-nav-label">{label}</span></button>"#,
            if active { " active" } else { "" },
            if active {
                r#" aria-current="page""#
            } else {
                ""
            },
            icon_at(key, 16)
        );
    }
    let _ = write!(
        o,
        r#"</nav><div class="ps-side-foot {}"><span class="ps-foot-dot" aria-hidden="true"></span><span class="gl-nav-label">{}</span><span class="ps-foot-ver gl-nav-label">{}</span></div></aside><div class="ps-main"><main id="main-content" tabindex="-1">"#,
        a.mode,
        if a.live() {
            "Engine online"
        } else if a.mode == "connecting" {
            "Connecting…"
        } else {
            "Demo mode"
        },
        if s(&a.config, "version").is_empty() {
            String::new()
        } else {
            format!("v{}", escape(s(&a.config, "version")))
        }
    );
    if a.update["offer"].is_object()
        && s(&a.update["offer"], "id") != a.dismissed
        && ["available", "ready", "error"].contains(&s(&a.update, "state"))
    {
        let _ = write!(
            o,
            r#"<div class="ps-update-notice" role="status"><span>Software update available · {}</span>{}{}</div>"#,
            e(&a.update["offer"]["version"]),
            btn("nav", "settings", "Review update"),
            btn("dismiss-update", "", "Later")
        );
    }
    if !editor_error && let Some(editor) = &a.editor {
        o.push_str(&editor_view(a, editor));
    } else {
        o.push_str(&view(a));
    }
    o.push_str("</main></div></div>");
    if editor_error {
        o.push_str(r#"<div class="ps-overlay center"><div class="ps-modal ps-recovery" role="dialog" aria-modal="true" aria-labelledby="editor-error-title"><h2 id="editor-error-title">This profile couldn't be opened</h2><p>The editor couldn't read the profile. Close the editor to return to your current view.</p><button type="button" id="close-editor-error" class="ps-btn ghost" data-action="close-editor">Close editor</button></div></div>"#);
    } else {
        if a.editor.is_none() && !a.drawer_profile.is_empty() {
            o.push_str(&drawer::quick_drawer(a));
        }
        if !a.audit_target.is_empty() {
            o.push_str(&audit::audit_drawer(a));
        }
        if !a.modal.is_empty() {
            o.push_str(&modal(a));
        }
        if !a.update_approval.is_null() {
            o.push_str(&update_approval(a));
        }
    }
    o.push_str(r#"<div class="ps-toaster" aria-live="polite">"#);
    for toast in &a.toasts {
        let _ = write!(
            o,
            r#"<div class="ps-toast {}" role="{}">{} {}</div>"#,
            if toast.error { "error" } else { "success" },
            if toast.error { "alert" } else { "status" },
            escape(&toast.text),
            btn("clear-message", &toast.id.to_string(), "×")
        );
    }
    o.push_str("</div>");
    o.push_str("</div>");
    o
}
fn locked(a: &App) -> String {
    format!(
        r#"<div class="ps-root"><div class="ps-locked"><form class="ps-locked-card" data-form="unlock"><div class="ps-locked-ic">{}</div><h1>This engine needs a token</h1><p>It is running and reachable — it just will not answer without one. Create a token with <code>numera-engine token create "dashboard"</code>, or use the value of <code>NUMERA_API_TOKEN</code>. In a desktop package, the CLI is in <code>engine/</code>; add <code>.exe</code> on Windows and select the same data directory as this installation.</p>{}<div class="ps-locked-err" role="alert">{}</div>{}<div class="ps-locked-note">Stored in this browser only. It is never sent anywhere but this engine.</div></form></div></div>"#,
        icon("key"),
        input(
            "form",
            "token",
            "API token",
            &a.form["token"],
            "password",
            "nmr_…"
        ),
        escape(&a.auth_error),
        primary(
            "unlock",
            if a.busy { "Checking…" } else { "Unlock" },
            a.busy || s(&a.form, "token").trim().is_empty()
        )
    )
}
pub fn view(a: &App) -> String {
    if let Some(message) = a.view_error.as_deref().or_else(|| {
        (a.view == "profiles" && a.profiles.iter().any(|profile| !profile.is_object()))
            .then_some("The profile list contains a record this dashboard cannot read.")
    }) {
        return format!(
            r#"<div class="ps-empty ps-recovery"><div role="alert"><h2>This view couldn't be displayed</h2><p>{}</p></div><button type="button" id="retry-view" class="ps-btn ghost" data-action="retry-view" {}>{}</button></div>"#,
            escape(message),
            if a.busy { "disabled" } else { "" },
            if a.busy { "Retrying…" } else { "Try again" }
        );
    }
    match a.view.as_str() {
        "profiles" => profiles(a),
        "health" => health(a),
        "engines" => engines(a),
        "extensions" => extensions(a),
        "proxies" => proxies(a),
        "folders" => folders(a),
        "automation" => automation(a),
        "workflows" => parity::workflows(a),
        "settings" => settings(a),
        "help" => help::help(a),
        v => format!(
            r#"<div class="ps-empty"><h2>{}</h2><p>This view is not available.</p></div>"#,
            escape(v)
        ),
    }
}

#[path = "render_profiles.rs"]
mod profiles;
pub use profiles::{profiles, summary};

#[path = "render_editor.rs"]
mod editor;
pub use editor::{editor_view, timezone};

#[path = "render_health.rs"]
mod health;
pub use health::probe;
use health::{folders, health};

#[path = "render_resources.rs"]
mod resources;
#[cfg(target_arch = "wasm32")]
pub(crate) use resources::engine_install_command;
pub use resources::{cloak, proxies};
use resources::{engines, extensions};

#[path = "render_settings.rs"]
mod settings;
use settings::{automation, settings, update_approval};
pub use settings::{cdp_snippet, update_panel};

#[path = "render_modal.rs"]
mod modal;
pub use modal::modal;

#[path = "render_gologin_modals.rs"]
pub mod gologin_modals;

#[path = "render_release.rs"]
mod release;

#[path = "render_parity.rs"]
mod parity;
#[cfg(target_arch = "wasm32")]
pub(crate) fn scrapling_tool(name: &str) -> Option<(&'static str, &'static str)> {
    parity::scrapling::tool_by_name(name).map(|t| (t.name, t.default_args))
}

#[path = "render_help.rs"]
mod help;

#[path = "render_audit.rs"]
mod audit;

#[path = "render_trash.rs"]
mod trash;

#[path = "render_drawer.rs"]
mod drawer;
