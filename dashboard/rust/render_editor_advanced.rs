use super::*;

fn hw_seg(
    p: &Value,
    key: &str,
    label: &str,
    opts: &[(&str, &str)],
    default: &str,
    tip: &str,
) -> String {
    let cur = if s(p, key).is_empty() {
        default
    } else {
        s(p, key)
    };
    let mut o = format!(
        r#"<div class="gl-hw-group"><span class="ps-flabel">{label}</span><div class="gl-pill-info-row"><div class="ps-seg" role="group" aria-label="{label}">"#
    );
    for (val, text) in opts {
        o.push_str(&button(
            "pick",
            &format!("editor|{key}|{val}"),
            text,
            if cur.eq_ignore_ascii_case(val) {
                "on"
            } else {
                ""
            },
            false,
        ));
    }
    o.push_str("</div>");
    o.push_str(&info_tip(tip));
    o.push_str("</div></div>");
    o
}

pub fn render_advanced(a: &App, ed: &Editor, p: &Value) -> String {
    let mut o = String::with_capacity(6144);
    if owns_identity(s(p, "engine")) {
        o.push_str(&hint(
            "Camoufox builds its own Firefox fingerprint from a persisted seed. Values below are stored for Chromium engines.",
        ));
    }
    // 1. Navigator
    o.push_str(&section("Navigator"));
    let ver_opts: Vec<(String, String)> = current_options(
        &p["browserVersion"],
        crate::catalogs::browser_version_options(),
    );
    let _ = write!(
        o,
        r#"<div class="gl-adv-pair"><div class="ps-field" style="margin:0"><label class="ps-flabel" for="editor-userAgent">User-Agent</label><div class="gl-ua-wrap"><input id="editor-userAgent" class="ps-in" type="text" data-scope="editor" data-field="userAgent" value="{}"><button type="button" class="gl-icon-btn" data-action="copy-ua" title="Copy User-Agent" aria-label="Copy User-Agent">{}</button><button type="button" class="gl-icon-btn" data-action="regen-fingerprint" title="Generate new fingerprint" aria-label="Generate new fingerprint">{}</button></div></div><div style="margin:0">{}</div></div>"#,
        e(&p["userAgent"]),
        icon_at("copy", 14),
        icon_at("refresh", 14),
        select(
            "editor",
            "browserVersion",
            "Browser version",
            &p["browserVersion"],
            ver_opts,
            false
        ),
    );
    let presets = crate::catalogs::presets();
    let res_src: &[String] = if s(p, "os").eq_ignore_ascii_case("android") {
        &presets.android_resolutions
    } else {
        &presets.desktop_resolutions
    };
    let res_opts: Vec<(String, String)> = res_src.iter().map(|r| (r.clone(), r.clone())).collect();
    o.push_str(r#"<div class="gl-narrow-field">"#);
    o.push_str(&select(
        "editor",
        "screen",
        "Screen Resolution",
        &p["screen"],
        current_options(&p["screen"], res_opts),
        false,
    ));
    o.push_str("</div>");
    let lang_auto = strings(&p["ipBased"]).contains(&"languages".into());
    o.push_str(r#"<div class="ps-field"><span class="ps-flabel">Languages</span><div class="gl-lang-inline">"#);
    if lang_auto {
        o.push_str(
            r#"<input id="editor-locale" class="ps-in" type="text" value="Automatic" disabled aria-label="Languages">"#,
        );
    } else {
        let _ = write!(
            o,
            r#"<select id="editor-locale" class="ps-in" data-scope="editor" data-field="locale" aria-label="Languages">"#
        );
        for (v, _) in LOCALES {
            let sel = if s(p, "locale") == v { " selected" } else { "" };
            let _ = write!(o, r#"<option value="{v}"{sel}>{v}</option>"#);
        }
        o.push_str("</select>");
    }
    let _ = write!(
        o,
        r#"{}<span class="gl-switch-label">Based on IP</span>{}{}</div>"#,
        ip_switch(p, "languages"),
        info_tip("Matches navigator.language and Accept-Language to your exit IP."),
        button(
            "open-lang-modal",
            "editor",
            "Edit",
            "ps-btn ghost sm",
            false
        ),
    );
    if !lang_auto {
        let _ = write!(
            o,
            r#"<div class="ps-lang-preview"><span>Accept-Language</span><code>{}</code></div>"#,
            escape(&accept_language(s(p, "locale")))
        );
    }
    o.push_str("</div>");
    let platform = match s(p, "os") {
        "macOS" => "MacIntel",
        "Linux" => "Linux x86_64",
        "Android" => "Linux armv8l",
        _ => "Win32",
    };
    o.push_str(r#"<div class="gl-narrow-field">"#);
    let _ = write!(
        o,
        r#"<div class="ps-field"><label class="ps-flabel" for="editor-platform-view">Platform</label><input id="editor-platform-view" class="ps-in" type="text" value="{platform}" disabled></div>"#
    );
    o.push_str(&select(
        "editor",
        "cores",
        "CPU Threads",
        &p["cores"],
        current_options(
            &p["cores"],
            presets
                .cpu_threads
                .iter()
                .map(|v| (v.to_string(), v.to_string()))
                .collect(),
        ),
        false,
    ));
    o.push_str(&select(
        "editor",
        "memory",
        "RAM",
        &p["memory"],
        current_options(
            &p["memory"],
            presets
                .ram_options
                .iter()
                .map(|v| (v.to_string(), format!("{v} GB")))
                .collect(),
        ),
        false,
    ));
    o.push_str("</div>");
    o.push_str(&toggle("dnt", "", "DoNotTrack", p["dnt"] == true, false));

    // 2. Fonts
    o.push_str(&section("Fonts"));
    let fonts_masked = !s(p, "fonts").eq_ignore_ascii_case("real");
    o.push_str(&toggle(
        "toggle-fonts-mask",
        "",
        "Enable fonts list masking",
        fonts_masked,
        false,
    ));
    if fonts_masked {
        let custom_fonts = s(p, "fontList");
        let list_preview: Vec<&str> = if custom_fonts.trim().is_empty() {
            font_hints(s(p, "os")).to_vec()
        } else {
            custom_fonts
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .take(12)
                .collect()
        };
        o.push_str(r#"<div class="gl-fonts-head"><span class="ps-flabel">Browser profile fonts list</span>"#);
        o.push_str(&button(
            "open-fonts-modal",
            "editor",
            "Edit",
            "ps-btn ghost sm",
            false,
        ));
        o.push_str(r#"</div><ul class="gl-fonts-preview">"#);
        for f in &list_preview {
            let _ = write!(o, "<li>{}</li>", escape(f));
        }
        o.push_str("</ul>");
        let total_fonts = crate::catalogs::fonts().len();
        let shown = list_preview.len();
        if total_fonts > shown {
            let _ = write!(
                o,
                r#"<div class="gl-fonts-more">…and {} more in full catalog</div>"#,
                total_fonts - shown
            );
        }
        if p["_fontsEditOpen"] == true {
            o.push_str(r#"<div style="margin-top:10px;max-width:460px">"#);
            o.push_str(&textarea(
                "editor",
                "fontList",
                "Font list (one per line)",
                &p["fontList"],
                5,
                "Leave empty to use the OS default set",
            ));
            o.push_str("</div>");
        }
    }

    // 3. Mask Media Devices
    o.push_str(&section("Mask Media Devices"));
    let media_masked = !s(p, "mediaDevices").eq_ignore_ascii_case("real");
    o.push_str(&toggle(
        "toggle-media-mask",
        "",
        "Mask Media Devices",
        media_masked,
        false,
    ));
    if media_masked {
        let _ = write!(
            o,
            r#"<div class="gl-media-grid"><label class="gl-media-row"><span>Video Inputs</span><input class="ps-in mono" type="number" min="0" max="8" data-scope="editor" data-field="mediaVideo" value="{}"></label><label class="gl-media-row"><span>Audio Inputs</span><input class="ps-in mono" type="number" min="0" max="8" data-scope="editor" data-field="mediaAudio" value="{}"></label><label class="gl-media-row"><span>Audio Outputs</span><input class="ps-in mono" type="number" min="0" max="8" data-scope="editor" data-field="mediaSpeakers" value="{}"></label></div>"#,
            number(p, "mediaVideo"),
            number(p, "mediaAudio"),
            p["mediaSpeakers"].as_u64().unwrap_or(1)
        );
    }

    // 4. Hardware
    o.push_str(&section("Hardware"));
    o.push_str(&hw_seg(
        p,
        "canvas",
        "Canvas",
        &[("Noise", "Noise"), ("Real", "Off"), ("Block", "Block")],
        "Noise",
        "Adds subtle per-profile noise or blocks canvas readouts.",
    ));
    o.push_str(&hw_seg(
        p,
        "clientRects",
        "Client Rects",
        &[("Noise", "Noise"), ("Real", "Off")],
        "Noise",
        "Masks DOMRect sub-pixel measurements.",
    ));
    o.push_str(&hw_seg(
        p,
        "audio",
        "Audio Context",
        &[("Noise", "Noise"), ("Real", "Off")],
        "Noise",
        "Adds deterministic noise to Web Audio readouts.",
    ));
    o.push_str(&hw_seg(
        p,
        "webglImage",
        "WebGL Image",
        &[("Noise", "Noise"), ("Real", "Off")],
        "Noise",
        "Adds noise to rendered WebGL canvas output.",
    ));
    let meta_real = s(p, "_webglMetaMode").eq_ignore_ascii_case("real")
        || (s(p, "_webglMetaMode").is_empty()
            && s(p, "webglVendor").is_empty()
            && s(p, "webglRenderer").is_empty());
    o.push_str(
        r#"<div class="gl-hw-group"><span class="ps-flabel">WebGL Metadata</span><div class="gl-pill-info-row"><div class="ps-seg" role="group" aria-label="WebGL Metadata">"#,
    );
    o.push_str(&button(
        "webgl-meta",
        "Mask",
        "Mask",
        if !meta_real { "on" } else { "" },
        false,
    ));
    o.push_str(&button(
        "webgl-meta",
        "Real",
        "Real",
        if meta_real { "on" } else { "" },
        false,
    ));
    o.push_str("</div>");
    o.push_str(&info_tip(
        "Mask replaces WebGL Vendor and Renderer. Real exposes your device's native GPU.",
    ));
    o.push_str("</div></div>");
    if !meta_real {
        o.push_str(r#"<div class="gl-narrow-field">"#);
        let vendors = crate::catalogs::webgl_vendors();
        let cur_vendor = s(p, "webglVendor");
        let vendor_opts: Vec<(String, String)> =
            vendors.iter().map(|v| ((*v).into(), (*v).into())).collect();
        o.push_str(&select(
            "editor",
            "webglVendor",
            "WebGL Vendor",
            &p["webglVendor"],
            current_options(&p["webglVendor"], vendor_opts),
            false,
        ));
        let paired = crate::catalogs::webgl_renderers(cur_vendor);
        let gpu_opts: Vec<(String, String)> = if paired.is_empty() {
            gpus(s(p, "os"))
                .iter()
                .map(|g| ((*g).into(), (*g).into()))
                .collect()
        } else {
            paired.iter().map(|g| (g.clone(), g.clone())).collect()
        };
        o.push_str(&select(
            "editor",
            "webglRenderer",
            "WebGL Renderer",
            &p["webglRenderer"],
            current_options(&p["webglRenderer"], gpu_opts),
            false,
        ));
        o.push_str("</div>");
    }

    // 5. Storage Options
    o.push_str(&section("Storage Options"));
    o.push_str(&keep(
        p,
        "clearOnStart",
        &[
            ("localStorage", "Enable Local Storage"),
            ("extensionData", "Enable Extension storage"),
            ("cookies", "Enable Cookies saving"),
            ("indexedDb", "Enable IndexedDB"),
            ("sessions", "Enable open tabs saving"),
        ],
    ));

    // 6. Other
    o.push_str(&section("Other"));
    o.push_str(&keep(
        p,
        "switchedOff",
        &[
            ("activeSessionLock", "Active session lock"),
            ("googleServices", "Enable Google services"),
            ("disableImageLoading", "Disable image loading"),
            ("disableVideoAutoplay", "Disable video autoplay"),
            ("systemExtensions", "Enable System Extensions"),
            ("vulnerablePlugins", "Enable potentially vulnerable plugins"),
        ],
    ));
    o.push_str(&keep(
        p,
        "clearOnStart",
        &[
            ("bookmarks", "Enable browser bookmark saving"),
            ("history", "Enable browser history saving"),
            ("passwords", "Enable password saving"),
        ],
    ));
    let start_mode =
        if s(p, "_startUrlMode") == "specified" || !s(p, "startupUrls").trim().is_empty() {
            "specified"
        } else if s(p, "_startUrlMode") == "newtab" {
            "newtab"
        } else {
            "previous"
        };
    o.push_str(r#"<div class="gl-narrow-field">"#);
    o.push_str(&select(
        "editor",
        "_startUrlMode",
        "Start URL",
        &json!(start_mode),
        vec![
            ("newtab".into(), "Open new tab page".into()),
            ("previous".into(), "Previously opened tabs".into()),
            ("specified".into(), "Specified pages".into()),
        ],
        false,
    ));
    o.push_str("</div>");
    if start_mode == "specified" {
        o.push_str(r#"<div style="max-width:460px">"#);
        o.push_str(&textarea(
            "editor",
            "startupUrls",
            "Startup URLs (one per line)",
            &p["startupUrls"],
            3,
            "https://example.org",
        ));
        o.push_str("</div>");
    }
    o.push_str(r#"<div style="max-width:460px">"#);
    o.push_str(&textarea(
        "editor",
        "launchArgs",
        "Launch arguments",
        &p["launchArgs"],
        3,
        "Example:\n--disable-gpu\n--start-maximized",
    ));
    o.push_str(&input(
        "editor",
        "dns",
        "Custom DNS",
        &p["dns"],
        "text",
        "1.1.1.1 or https://doh.example.net/dns-query",
    ));
    o.push_str("</div>");
    o.push_str(&hw_seg(
        p,
        "webrtc",
        "WebRTC",
        &[
            ("Altered", "Based on IP"),
            ("Disabled", "Off"),
            ("Real", "Real"),
        ],
        "Altered",
        "Based on IP substitutes the exit IP; Off disables WebRTC; Real exposes local candidates.",
    ));

    // 7. Numera extras tucked cleanly below
    o.push_str(
        r#"<details class="gl-extra-details"><summary>Warm-up, network identity &amp; trust check</summary><div class="gl-extra-body">"#,
    );
    o.push_str(&seg(
        "editor",
        "mac_address_mode",
        "MAC address",
        if s(p, "mac_address_mode").is_empty() {
            "off"
        } else {
            s(p, "mac_address_mode")
        },
        &["off", "manual", "generate", "noise"],
    ));
    o.push_str(&row(input(
        "editor",
        "mac_address",
        "MAC address (AA:BB:CC:DD:EE:FF)",
        &p["mac_address"],
        "text",
        "02:1A:2B:3C:4D:5E",
    ) + &input(
        "editor",
        "device_name",
        "Device name",
        &p["device_name"],
        "text",
        "DESKTOP-NUMERA",
    )));
    o.push_str(&select(
        "form",
        "preset",
        "Warm-up vertical",
        &a.form["preset"],
        PRESETS.map(|(v, l)| (v.into(), l.into())).to_vec(),
        false,
    ));
    o.push_str(r#"<div class="gl-inline-actions" style="margin-bottom:12px">"#);
    o.push_str(&button(
        "warm-now",
        "",
        "Warm up 5 min",
        "ps-btn ghost sm",
        !a.live() || p["_new"] == true || a.busy,
    ));
    o.push_str(&toggle(
        "schedule",
        "",
        "Schedule recurring warm-up",
        a.schedule.is_object(),
        !a.live() || p["_new"] == true || a.busy,
    ));
    o.push_str("</div>");
    if a.schedule.is_object() {
        o.push_str(&row(input(
            "schedule",
            "everyHours",
            "Every (hours)",
            &a.schedule["everyHours"],
            "number",
            "",
        )
        .replace(
            "type=\"number\"",
            &format!(
                "type=\"number\" min=\"0.25\" max=\"720\" step=\"0.25\" {}",
                if a.busy { "disabled" } else { "" }
            ),
        ) + &select(
            "schedule",
            "preset",
            "Vertical",
            &a.schedule["preset"],
            PRESETS.map(|(v, l)| (v.into(), l.into())).to_vec(),
            a.busy,
        )));
    }
    o.push_str(r#"<div class="gl-inline-actions">"#);
    for (k, l) in [
        ("trust", "Run trust check"),
        ("tls", "Check TLS / JA3"),
        ("align", "Auto-adjust"),
    ] {
        o.push_str(&button(
            "probe",
            k,
            l,
            "ps-btn ghost sm",
            !a.live() || p["_new"] == true || a.busy,
        ));
    }
    o.push_str("</div>");
    o.push_str(&probe(&ed.probe));
    if p["_new"] != true {
        o.push_str(&parity::profile_metadata(a, ed));
    }
    o.push_str("</div></details>");
    o
}
