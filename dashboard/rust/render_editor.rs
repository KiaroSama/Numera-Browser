use super::*;

#[path = "render_editor_tabs.rs"]
mod tabs;

#[path = "render_editor_advanced.rs"]
mod advanced;

const GOLOGIN_TABS: [(&str, &str); 8] = [
    ("overview", "Overview"),
    ("proxy", "Proxy"),
    ("timezone", "Timezone"),
    ("extensions", "Extensions"),
    ("bookmarks", "Bookmarks"),
    ("geolocation", "Geolocation"),
    ("cookies", "Cookies"),
    ("advanced", "Advanced"),
];

pub fn timezone(p: &Value, zones: &[String], valid: bool) -> String {
    let auto = strings(&p["ipBased"]).contains(&"timezone".into());
    let mut o = format!(
        r#"<div class="gl-switch-line"><div class="gl-switch-row"><span class="gl-switch-label">Fill timezone based on the external IP</span>{}</div>{}</div>"#,
        ip_switch(p, "timezone"),
        if !auto {
            format!(
                r#"<span class="gl-warn-ico" title="Manual timezone does not automatically match your proxy IP">{}</span>"#,
                icon_at("warning", 15)
            )
        } else {
            String::new()
        }
    );
    if !auto {
        let cur = s(p, "timezone");
        let _ = write!(
            o,
            r#"<div class="ps-field"><label class="ps-sr-only" for="editor-timezone">Timezone</label><input id="editor-timezone" class="ps-in gl-tz-select" data-scope="editor" data-field="timezone" value="{}" list="numera-timezones" placeholder="Select timezone" spellcheck="false" {}><datalist id="numera-timezones">"#,
            e(&p["timezone"]),
            if valid { "" } else { r#"aria-invalid="true""# },
        );
        for z in zones {
            let lbl = crate::catalogs::timezone_label(z);
            if lbl != *z {
                let _ = write!(
                    o,
                    r#"<option value="{}" label="{}"></option>"#,
                    escape(z),
                    escape(&lbl)
                );
            } else {
                let _ = write!(o, r#"<option value="{}"></option>"#, escape(z));
            }
        }
        if zones.len() < 100 {
            for tz in crate::catalogs::timezones() {
                if !zones.iter().any(|z| z == &tz.id) {
                    let _ = write!(
                        o,
                        r#"<option value="{}" label="{}"></option>"#,
                        escape(&tz.id),
                        escape(&crate::catalogs::timezone_label(&tz.id))
                    );
                }
            }
        }
        o.push_str("</datalist>");
        if !valid && !cur.is_empty() {
            o.push_str(&hint("This browser doesn't recognize that timezone."));
        }
        o.push_str("</div>");
    }
    o
}

/// GoLogin-faithful in-page New / Edit Browser Profile workspace (no modal overlay).
pub fn editor_view(a: &App, ed: &Editor) -> String {
    let p = &ed.draft;
    let is_new = p["_new"] == true;
    let camoufox = matches!(
        if s(p, "engine").is_empty() {
            a.default_engine()
        } else {
            s(p, "engine")
        },
        "camoufox"
    );
    let mobile = s(p, "os").eq_ignore_ascii_case("android");
    let active_tab = normalize_tab(&ed.tab);
    let inert = if ed.editable() { "" } else { "inert" };
    let mut folders = a.folders();
    if !s(p, "folder").is_empty() && !folders.iter().any(|f| f == s(p, "folder")) {
        folders.insert(0, s(p, "folder").into());
    }
    let folder_opts = std::iter::once((String::new(), "No folder".into()))
        .chain(folders.into_iter().map(|f| (f.clone(), f)))
        .collect::<Vec<_>>();
    let mut o = String::with_capacity(6144);
    let _ = write!(
        o,
        r#"<section class="ps-editor gl-editor-page" aria-busy="{}" aria-label="{}"><div class="gl-editor-left"><header class="gl-editor-head" {inert}><div class="gl-editor-title-row"><h1 class="gl-editor-h1">{}</h1></div><div class="gl-editor-identity">{}{}</div></header><nav class="ps-tabs gl-editor-tabs" role="tablist" aria-label="Profile sections" {inert}>"#,
        ed.saving,
        if is_new {
            "New Browser Profile"
        } else {
            "Edit Browser Profile"
        },
        if is_new {
            "New Browser Profile"
        } else {
            "Edit Browser Profile"
        },
        input_with_name(
            "editor",
            "name",
            "Name",
            &p["name"],
            "text",
            "Enter profile name",
            "Profile name"
        ),
        select(
            "editor",
            "folder",
            "Folder",
            &p["folder"],
            folder_opts,
            false
        ),
    );
    for (id, label) in GOLOGIN_TABS {
        let is_active = active_tab == id;
        let _ = write!(
            o,
            r#"<button type="button" role="tab" aria-selected="{is_active}" class="ps-tab{}" data-action="tab" data-id="{id}" {}>{label}</button>"#,
            if is_active { " active" } else { "" },
            if !ed.editable() { "disabled" } else { "" }
        );
    }
    let body = if active_tab == "advanced" {
        advanced::render_advanced(a, ed, p)
    } else {
        tabs::render_tab(a, ed, active_tab, camoufox, mobile)
    };
    let _ = write!(
        o,
        r#"</nav><div class="ps-editor-main" {inert}><div class="ps-editor-body">{body}</div></div>"#
    );
    if !ed.message.is_empty() {
        let _ = write!(
            o,
            r#"<div role="status" class="ps-save-status">{}</div>"#,
            escape(&ed.message)
        );
    }
    for (index, path) in ed.conflicts.iter().enumerate() {
        let hidden = path[0] == "proxy" && (path.len() == 1 || path[1] == "pass");
        let _ = write!(
            o,
            r#"<div role="group" aria-label="Resolve {} conflict" class="ps-conflict"><strong>{}</strong><span>My edit: {} · Latest: {}</span>{}{}</div>"#,
            escape(&path.join(".")),
            escape(&path.join(".")),
            if hidden {
                "(hidden)".into()
            } else {
                e(field(p, path))
            },
            if hidden {
                "(hidden)".into()
            } else {
                e(field(&ed.base, path))
            },
            btn("resolve-mine", &index.to_string(), "Keep my edit"),
            btn("resolve-latest", &index.to_string(), "Use latest")
        );
    }
    let _ = write!(
        o,
        r#"<footer class="gl-editor-foot">{}{}</footer></div>{}</section>"#,
        primary(
            "save",
            if ed.saving {
                "Saving…"
            } else if is_new {
                "Create Profile"
            } else {
                "Save changes"
            },
            !ed.editable() || text(&p["name"]).is_empty() || camoufox && mobile
        ),
        button("close-editor", "", "Cancel", "ps-btn ghost sm", ed.saving),
        summary(p)
    );
    o
}

pub(super) fn ip_switch(p: &Value, signal: &str) -> String {
    let on = strings(&p["ipBased"]).contains(&signal.into());
    format!(
        r#"<button type="button" role="switch" aria-checked="{on}" aria-label="Fill {signal} based on the external IP" data-action="ip" data-id="{signal}" class="ps-toggle{}"><span class="ps-toggle-track"><span class="ps-toggle-thumb"></span></span></button>"#,
        if on { " on" } else { "" },
    )
}

pub(super) fn info_tip(text: &str) -> String {
    format!(
        r#"<span class="gl-info-ico" title="{}" aria-label="{}">{}</span>"#,
        escape(text),
        escape(text),
        icon_at("info", 14)
    )
}

pub(super) fn keep(p: &Value, key: &str, items: &[(&str, &str)]) -> String {
    let mut o = String::from(r#"<div class="gl-toggle-stack">"#);
    let off = strings(&p[key]);
    for (k, l) in items {
        let on = !off.contains(&k.to_string());
        o.push_str(&toggle("keep", &format!("{key}|{k}"), l, on, false));
    }
    o.push_str("</div>");
    o
}
