use super::*;

fn edit_row(label: &str, control: String) -> String {
    format!(
        r#"<div class="gl-drawer-edit-row"><span class="gl-drawer-edit-label">{label}</span>{control}</div>"#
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

struct EditSpec<'a> {
    key: &'a str,
    field: &'a str,
    display: &'a str,
    placeholder: &'a str,
    input_val: &'a str,
    save_action: &'a str,
    aria: &'a str,
    extra_attr: &'a str,
}

fn click_to_edit(a: &App, spec: EditSpec<'_>) -> String {
    if s(&a.form, "drawerEdit") == spec.key {
        format!(
            r#"<div class="gl-drawer-inline-pair"><input class="ps-in gl-drawer-inline-in" type="text" data-scope="form" data-field="{}" value="{}" placeholder="{}" aria-label="{}"{}>{}{}</div>"#,
            spec.field,
            escape(spec.input_val),
            escape(spec.placeholder),
            spec.aria,
            spec.extra_attr,
            button(spec.save_action, "", "Save", "ps-btn primary sm", a.busy),
            button(
                "drawer-cancel-edit",
                "",
                &icon_at("x", 12),
                "ps-btn ghost sm",
                false
            ),
        )
    } else {
        let empty = spec.display.trim().is_empty();
        let shown = if empty {
            spec.placeholder
        } else {
            spec.display
        };
        format!(
            r#"<button type="button" class="gl-drawer-link-btn{}" data-action="drawer-edit" data-id="{}" title="Click to edit {}"><span>{}</span><span class="gl-drawer-edit-cue">Edit</span></button>"#,
            if empty { " muted" } else { "" },
            spec.key,
            spec.aria,
            escape(shown),
        )
    }
}

fn toggle_chip(action: &str, id: &str, active: bool, on_label: &str, off_label: &str) -> String {
    format!(
        r#"<button type="button" class="gl-drawer-badge{}" data-action="{action}" data-id="{id}">{}</button>"#,
        if active { "" } else { " manual" },
        if active { on_label } else { off_label }
    )
}

pub(super) fn body_sections(a: &App, p: &Value, id: &str, proxy_label: &str) -> String {
    let ip_based = strings(&p["ipBased"]);
    let lang_ip = ip_based.contains(&"languages".into());
    let tz_ip = ip_based.contains(&"timezone".into());
    let geo_ip = ip_based.contains(&"geolocation".into());
    let lang_txt = if lang_ip {
        "Automatic".into()
    } else {
        text(&p["locale"])
    };
    let tz_val = if s(&a.form, "drawerTimezone").is_empty() {
        s(p, "timezone")
    } else {
        s(&a.form, "drawerTimezone")
    };
    let name_val = if s(&a.form, "drawerName").is_empty() {
        s(p, "name")
    } else {
        s(&a.form, "drawerName")
    };
    let note_val = if s(&a.form, "drawerNote").is_empty() {
        s(p, "notes")
    } else {
        s(&a.form, "drawerNote")
    };
    let mut o = String::with_capacity(4096);
    let folder_val = if s(&a.form, "drawerFolder").is_empty() {
        s(p, "folder")
    } else {
        s(&a.form, "drawerFolder")
    };
    let screen_val = if s(&a.form, "drawerScreen").is_empty() {
        s(p, "screen")
    } else {
        s(&a.form, "drawerScreen")
    };
    let args_val = if s(&a.form, "drawerLaunchArgs").is_empty() {
        s(p, "launchArgs")
    } else {
        s(&a.form, "drawerLaunchArgs")
    };
    let bm_val = if s(&a.form, "drawerBookmarks").is_empty() {
        s(p, "bookmarks")
    } else {
        s(&a.form, "drawerBookmarks")
    };
    o.push_str(&edit_row(
        "Name",
        click_to_edit(
            a,
            EditSpec {
                key: "name",
                field: "drawerName",
                display: s(p, "name"),
                placeholder: "Profile name",
                input_val: name_val,
                save_action: "drawer-save-name",
                aria: "Profile name",
                extra_attr: "",
            },
        ),
    ));
    o.push_str(&edit_row(
        "Note",
        click_to_edit(
            a,
            EditSpec {
                key: "note",
                field: "drawerNote",
                display: s(p, "notes").lines().next().unwrap_or(""),
                placeholder: "+ Add note",
                input_val: note_val,
                save_action: "drawer-save-note",
                aria: "Profile note",
                extra_attr: "",
            },
        ),
    ));
    o.push_str(&edit_row(
        "Folders",
        click_to_edit(
            a,
            EditSpec {
                key: "folder",
                field: "drawerFolder",
                display: s(p, "folder"),
                placeholder: "+ Add folder",
                input_val: folder_val,
                save_action: "drawer-save-folder",
                aria: "Folder",
                extra_attr: "",
            },
        ),
    ));
    let px_actions = if p["proxy"].is_object() {
        button(
            "drawer-clear-proxy",
            "",
            "Remove",
            "ps-btn ghost sm",
            a.busy,
        )
    } else {
        button(
            "open-tab-for-profile",
            &format!("{id}|proxy"),
            "+ Add",
            "ps-btn ghost sm",
            false,
        )
    };
    o.push_str(&edit_row(
        "Proxy",
        format!(
            r#"<div class="gl-drawer-inline-pair"><button type="button" class="gl-drawer-link-btn" data-action="open-tab-for-profile" data-id="{id}|proxy" title="{}">{}</button>{px_actions}</div>"#,
            escape(proxy_label),
            escape(proxy_label)
        ),
    ));
    o.push_str(&edit_row(
        "Languages",
        format!(
            r#"<div class="gl-drawer-inline-pair"><button type="button" class="gl-drawer-link-btn" data-action="open-lang-modal" data-id="drawer">{} <span>Edit</span></button>{}</div>"#,
            escape(&lang_txt),
            toggle_chip("drawer-toggle-ip", "languages", lang_ip, "Based on IP", "Manual")
        ),
    ));
    let tz_ctrl = if tz_ip {
        format!(
            r#"<div class="gl-drawer-inline-pair"><span class="gl-drawer-link-btn muted">Based on IP</span>{}</div>"#,
            toggle_chip(
                "drawer-toggle-ip",
                "timezone",
                true,
                "Based on IP",
                "Manual"
            )
        )
    } else {
        format!(
            r#"<div class="gl-drawer-inline-pair">{}{}</div>"#,
            click_to_edit(
                a,
                EditSpec {
                    key: "timezone",
                    field: "drawerTimezone",
                    display: s(p, "timezone"),
                    placeholder: "Select timezone",
                    input_val: tz_val,
                    save_action: "drawer-save-timezone",
                    aria: "Timezone",
                    extra_attr: r#" list="numera-timezones""#,
                },
            ),
            toggle_chip(
                "drawer-toggle-ip",
                "timezone",
                false,
                "Based on IP",
                "Manual"
            )
        )
    };
    o.push_str(&edit_row("Timezone", tz_ctrl));
    let cur_geo = s(p, "geo");
    let mut geo_btns = String::from(r#"<div class="gl-drawer-inline-pair">"#);
    for mode in ["Prompt", "Allow", "Block"] {
        let on = cur_geo.eq_ignore_ascii_case(mode);
        geo_btns.push_str(&toggle_chip("drawer-set-geo", mode, on, mode, mode));
    }
    if !cur_geo.eq_ignore_ascii_case("block") {
        geo_btns.push_str(&toggle_chip(
            "drawer-toggle-ip",
            "geolocation",
            geo_ip,
            "IP",
            "Man",
        ));
    }
    geo_btns.push_str("</div>");
    o.push_str(&edit_row("Geolocation", geo_btns));
    o.push_str(&edit_row(
        "Resolution",
        click_to_edit(
            a,
            EditSpec {
                key: "screen",
                field: "drawerScreen",
                display: s(p, "screen"),
                placeholder: "1920x1080",
                input_val: screen_val,
                save_action: "drawer-save-screen",
                aria: "Screen resolution",
                extra_attr: "",
            },
        ),
    ));
    o.push_str(&edit_row(
        "Cookies",
        button(
            "open-tab-for-profile",
            &format!("{id}|cookies"),
            "Manage cookies",
            "ps-btn ghost sm",
            false,
        ),
    ));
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
            "{}{}{}",
            edit_row(
                "OS",
                format!(
                    "{} ({})",
                    escape(s(p, "os")),
                    escape(s(p, "browserVersion"))
                )
            ),
            edit_row("Engine", escape(engine_label(s(p, "engine")))),
            edit_row(
                "User-Agent",
                format!(
                    r#"<span class="gl-drawer-link-btn" title="{}">{}</span>"#,
                    escape(s(p, "userAgent")),
                    escape(s(p, "userAgent"))
                )
            ),
        ),
    ));
    o.push_str(&accordion(
        a,
        "proxy",
        "Proxy & Location",
        format!(
            "{}{}",
            edit_row("Proxy", escape(proxy_label)),
            edit_row("Country", escape(s(&p["proxy"], "country"))),
        ),
    ));
    o.push_str(&accordion(
        a,
        "browser",
        "Browser",
        format!(
            "{}{}{}",
            edit_row(
                "Do Not Track",
                toggle_chip("drawer-toggle-dnt", "", p["dnt"] == true, "On", "Off")
            ),
            edit_row(
                "Launch args",
                click_to_edit(
                    a,
                    EditSpec {
                        key: "launchArgs",
                        field: "drawerLaunchArgs",
                        display: s(p, "launchArgs"),
                        placeholder: "+ Add launch args",
                        input_val: args_val,
                        save_action: "drawer-save-launch-args",
                        aria: "Launch arguments",
                        extra_attr: "",
                    },
                ),
            ),
            edit_row(
                "Bookmarks",
                click_to_edit(
                    a,
                    EditSpec {
                        key: "bookmarks",
                        field: "drawerBookmarks",
                        display: s(p, "bookmarks"),
                        placeholder: "+ Add bookmarks",
                        input_val: bm_val,
                        save_action: "drawer-save-bookmarks",
                        aria: "Bookmarks",
                        extra_attr: "",
                    },
                ),
            ),
        ),
    ));
    let off = strings(&p["clearOnStart"]);
    o.push_str(&accordion(
        a,
        "storage",
        "Storage",
        format!(
            "{}{}{}",
            edit_row(
                "Local Storage",
                toggle_chip(
                    "drawer-toggle-clear",
                    "localStorage",
                    !off.contains(&"localStorage".into()),
                    "Keep",
                    "Clear"
                )
            ),
            edit_row(
                "Extension Data",
                toggle_chip(
                    "drawer-toggle-clear",
                    "extensionData",
                    !off.contains(&"extensionData".into()),
                    "Keep",
                    "Clear"
                )
            ),
            edit_row(
                "IndexedDB",
                toggle_chip(
                    "drawer-toggle-clear",
                    "indexedDb",
                    !off.contains(&"indexedDb".into()),
                    "Keep",
                    "Clear"
                )
            ),
        ),
    ));
    o.push_str(&accordion(
        a,
        "hardware",
        "Hardware",
        format!(
            "{}{}{}{}{}",
            edit_row(
                "CPU / RAM",
                format!(
                    "{} threads · {} GB",
                    escape(&text(&p["cores"])),
                    escape(&text(&p["memory"]))
                )
            ),
            edit_row(
                "Canvas",
                toggle_chip(
                    "drawer-pick-hw",
                    &format!(
                        "canvas|{}",
                        if s(p, "canvas").eq_ignore_ascii_case("real") {
                            "Noise"
                        } else {
                            "Real"
                        }
                    ),
                    !s(p, "canvas").eq_ignore_ascii_case("real"),
                    s(p, "canvas"),
                    "Real"
                )
            ),
            edit_row(
                "Audio",
                toggle_chip(
                    "drawer-pick-hw",
                    &format!(
                        "audio|{}",
                        if s(p, "audio").eq_ignore_ascii_case("real") {
                            "Noise"
                        } else {
                            "Real"
                        }
                    ),
                    !s(p, "audio").eq_ignore_ascii_case("real"),
                    s(p, "audio"),
                    "Real"
                )
            ),
            edit_row(
                "WebGL Image",
                toggle_chip(
                    "drawer-pick-hw",
                    &format!(
                        "webglImage|{}",
                        if s(p, "webglImage").eq_ignore_ascii_case("real") {
                            "Noise"
                        } else {
                            "Real"
                        }
                    ),
                    !s(p, "webglImage").eq_ignore_ascii_case("real"),
                    s(p, "webglImage"),
                    "Real"
                )
            ),
            edit_row(
                "Fonts",
                button(
                    "open-fonts-modal",
                    "drawer",
                    "Edit fonts",
                    "ps-btn ghost sm",
                    false
                )
            ),
        ),
    ));
    o.push_str("</div>");
    o
}
