use super::*;

#[path = "render_editor_tabs.rs"]
mod tabs;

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
    let proxy = p["proxy"].is_object();
    let mut o = format!(
        r#"<div class="ps-field"><label class="ps-flabel" for="editor-timezone">Timezone</label><div class="ps-seg">{}{}</div><input id="editor-timezone" class="ps-in mono" data-scope="editor" data-field="timezone" value="{}" list="numera-timezones" placeholder="Region/City" spellcheck="false" {} {}><datalist id="numera-timezones">"#,
        button(
            "timezone-auto",
            "",
            "Auto",
            if auto { "on" } else { "" },
            !proxy
        ),
        button(
            "timezone-manual",
            "",
            "Manual",
            if !auto { "on" } else { "" },
            false
        ),
        e(&p["timezone"]),
        if valid { "" } else { r#"aria-invalid="true""# },
        if auto && proxy { "disabled" } else { "" }
    );
    for z in zones {
        let _ = write!(o, r#"<option value="{}"></option>"#, escape(z));
    }
    o.push_str("</datalist>");
    if !auto && !valid && !s(p, "timezone").is_empty() {
        o.push_str(&hint("Not a zone this browser knows."));
    }
    o.push_str("</div>");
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
    let issues = coherence(p);
    let score = 100usize.saturating_sub(issues.len() * 22);
    let (coherence_class, coherence_msg) = if issues.is_empty() {
        (
            "ps-coh-ok",
            "All signals agree — this identity reads like one real device.".into(),
        )
    } else {
        ("ps-coh-iss", escape(&issues.join(" · ")))
    };
    let mut o = String::with_capacity(6144);
    let _ = write!(
        o,
        r#"<section class="ps-editor gl-editor-page" aria-busy="{}" aria-label="{}"><header class="gl-editor-head" {inert}><div class="gl-editor-title-row">{}<h1 class="gl-editor-h1">{}</h1></div><div class="gl-editor-identity">{}{}</div><div class="ps-coh"><div class="ps-coh-top"><span class="ps-coh-h">Fingerprint coherence</span><span class="ps-coh-score">{score}%</span></div><div class="{coherence_class}">{coherence_msg}</div></div></header><nav class="ps-tabs gl-editor-tabs" role="tablist" aria-label="Profile sections" {inert}>"#,
        ed.saving,
        if is_new {
            "New Browser Profile"
        } else {
            "Edit Browser Profile"
        },
        button(
            "close-editor",
            "",
            &format!("{} Back", icon_at("arrow-left", 14)),
            "ps-btn ghost sm",
            ed.saving
        ),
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
    let _ = write!(
        o,
        r#"</nav><div class="ps-editor-main gl-editor-grid" {inert}><div class="ps-editor-body gl-editor-body">{}</div>{}</div>"#,
        tabs::render_tab(a, ed, active_tab, camoufox, mobile),
        summary(p)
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
        r#"<footer class="gl-editor-foot">{}{}</footer></section>"#,
        primary(
            "save",
            if ed.saving {
                "Saving…"
            } else if is_new {
                "Create profile"
            } else {
                "Save changes"
            },
            !ed.editable() || text(&p["name"]).is_empty() || camoufox && mobile
        ),
        button("close-editor", "", "Cancel", "ps-btn ghost", ed.saving),
    );
    o
}

fn ip_switch(p: &Value, signal: &str) -> String {
    let on = strings(&p["ipBased"]).contains(&signal.into());
    button(
        "ip",
        signal,
        if on { "Auto (IP)" } else { "Manual" },
        if on { "ps-ipsw on" } else { "ps-ipsw" },
        !p["proxy"].is_object(),
    )
}

fn keep(p: &Value, key: &str, items: &[(&str, &str)]) -> String {
    let mut o = String::from(r#"<div class="ps-keep">"#);
    let off = strings(&p[key]);
    for (k, l) in items {
        let on = !off.contains(&k.to_string());
        o.push_str(&button(
            "keep",
            &format!("{key}|{k}"),
            &format!(
                r#"<span class="ps-keep-box">{}</span><span>{l}</span>"#,
                if on { "✓" } else { "" }
            ),
            if on {
                "ps-keep-item on"
            } else {
                "ps-keep-item"
            },
            false,
        ));
    }
    o.push_str("</div>");
    o
}
