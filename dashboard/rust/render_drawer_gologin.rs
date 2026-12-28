use super::*;

fn kv_row(label: &str, value: &str) -> String {
    format!(
        r#"<div class="gl-drawer-kv-row"><dt>{}</dt><dd title="{}">{}</dd></div>"#,
        escape(label),
        escape(value),
        escape(if value.is_empty() { "—" } else { value })
    )
}

fn accordion(a: &App, key: &str, title: &str, body: String) -> String {
    let open = a.drawer_sections.contains(key);
    let mut o = format!(
        r#"<button type="button" class="gl-drawer-acc-btn" data-action="drawer-section" data-id="{key}" aria-expanded="{open}"><span>{title}</span><span aria-hidden="true">{}</span></button>"#,
        icon_at(
            if open {
                "chevron-down"
            } else {
                "chevron-right"
            },
            14
        )
    );
    if open {
        let _ = write!(o, r#"<div class="gl-drawer-acc-panel">{body}</div>"#);
    }
    o
}

pub(super) fn body_sections(a: &App, p: &Value, id: &str, proxy_label: &str) -> String {
    let ip_based = strings(&p["ipBased"]);
    let lang = if ip_based.contains(&"languages".into()) {
        "Based on IP".into()
    } else {
        text(&p["locale"])
    };
    let tz = if ip_based.contains(&"timezone".into()) {
        "Based on IP".into()
    } else {
        text(&p["timezone"])
    };
    let geo = if s(p, "geo").eq_ignore_ascii_case("block") {
        "Block".into()
    } else if ip_based.contains(&"geolocation".into()) {
        format!("{} (based on IP)", s(p, "geo"))
    } else {
        text(&p["geo"])
    };
    let notes = if s(p, "notes").trim().is_empty() {
        "Add note".into()
    } else {
        text(&p["notes"])
    };
    let cookie_hint = if s(p, "clearOnStart").contains("cookies") {
        "Cleared on launch"
    } else {
        "Saved between launches"
    };
    let mut o = String::with_capacity(2048);
    o.push_str(r#"<dl class="gl-drawer-kv">"#);
    o.push_str(&kv_row("Name", s(p, "name")));
    o.push_str(&kv_row("Note", &notes));
    o.push_str(&kv_row("Folders", s(p, "folder")));
    o.push_str(&kv_row("Proxy", proxy_label));
    o.push_str(&kv_row("Languages", &lang));
    o.push_str(&kv_row("Timezone", &tz));
    o.push_str(&kv_row("Geolocation", &geo));
    o.push_str(&kv_row("Resolution", s(p, "screen")));
    o.push_str(&kv_row("Cookies", cookie_hint));
    o.push_str("</dl>");
    o.push_str(&button(
        "drawer-regen-fingerprint",
        id,
        &format!("{} Refresh fingerprint", icon_at("refresh", 13)),
        "ps-btn gl-btn-outline-accent sm gl-drawer-refresh",
        a.busy,
    ));
    o.push_str(r#"<div class="gl-drawer-acc-list">"#);
    o.push_str(&accordion(
        a,
        "overview",
        "Profile Overview",
        format!(
            r#"<dl class="gl-drawer-kv">{}{}{}</dl>"#,
            kv_row(
                "OS",
                &format!("{} ({})", s(p, "os"), s(p, "browserVersion"))
            ),
            kv_row("Engine", engine_label(s(p, "engine"))),
            kv_row("User-Agent", s(p, "userAgent")),
        ),
    ));
    o.push_str(&accordion(
        a,
        "proxy",
        "Proxy & Location",
        format!(
            r#"<dl class="gl-drawer-kv">{}{}{}</dl>"#,
            kv_row("Proxy", proxy_label),
            kv_row("Country", s(&p["proxy"], "country")),
            kv_row("DNS", s(p, "dns")),
        ),
    ));
    o.push_str(&accordion(
        a,
        "browser",
        "Browser",
        format!(
            r#"<dl class="gl-drawer-kv">{}{}{}</dl>"#,
            kv_row("Browser", &format!("Chrome {}", s(p, "browserVersion"))),
            kv_row("Do Not Track", if p["dnt"] == true { "On" } else { "Off" }),
            kv_row("Launch args", s(p, "launchArgs")),
        ),
    ));
    let off = strings(&p["clearOnStart"]);
    o.push_str(&accordion(
        a,
        "storage",
        "Storage",
        format!(
            r#"<dl class="gl-drawer-kv">{}{}{}</dl>"#,
            kv_row(
                "Local Storage",
                if off.contains(&"localStorage".into()) {
                    "Clear"
                } else {
                    "Keep"
                }
            ),
            kv_row(
                "Extension Data",
                if off.contains(&"extensionData".into()) {
                    "Clear"
                } else {
                    "Keep"
                }
            ),
            kv_row(
                "IndexedDB",
                if off.contains(&"indexedDb".into()) {
                    "Clear"
                } else {
                    "Keep"
                }
            ),
        ),
    ));
    o.push_str(&accordion(
        a,
        "hardware",
        "Hardware",
        format!(
            r#"<dl class="gl-drawer-kv">{}{}{}{}{}</dl>"#,
            kv_row(
                "CPU / RAM",
                &format!("{} threads · {} GB", text(&p["cores"]), text(&p["memory"]))
            ),
            kv_row("Canvas", s(p, "canvas")),
            kv_row("Audio", s(p, "audio")),
            kv_row("WebGL Image", s(p, "webglImage")),
            kv_row("WebGL GPU", s(p, "webglRenderer")),
        ),
    ));
    o.push_str("</div>");
    o
}
