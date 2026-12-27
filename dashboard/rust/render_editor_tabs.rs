use super::*;

pub fn render_tab(a: &App, ed: &Editor, tab: &str, camoufox: bool, mobile: bool) -> String {
    let p = &ed.draft;
    let mut o = String::with_capacity(3072);
    match tab {
        "overview" => {
            o.push_str(&section("Operating System"));
            o.push_str(&select(
                "editor",
                "osPreset",
                "Device preset (6 OS targets)",
                &p["osPreset"],
                std::iter::once((String::new(), "Custom / match OS".into()))
                    .chain(
                        OS_PRESETS
                            .iter()
                            .filter(|(_, _, base)| !camoufox || *base != "Android")
                            .map(|(id, label, _)| ((*id).into(), (*label).into())),
                    )
                    .collect(),
                false,
            ));
            o.push_str(&row(seg(
                "editor",
                "os",
                "Operating system",
                s(p, "os"),
                if camoufox { &OS[..3] } else { &OS },
            ) + &input(
                "editor",
                "browserVersion",
                "Browser version",
                &p["browserVersion"],
                "text",
                "128.0.0.0",
            )));
            o.push_str(&textarea(
                "editor",
                "userAgent",
                "User-Agent",
                &p["userAgent"],
                2,
                "",
            ));
            o.push_str(&select(
                "editor",
                "engine",
                "Launch engine",
                &p["engine"],
                engine_opts("Engine default")
                    .into_iter()
                    .filter(|(id, _)| {
                        !mobile
                            || id == s(p, "engine")
                            || (id != "camoufox"
                                && !(id.is_empty() && a.default_engine() == "camoufox"))
                    })
                    .collect(),
                false,
            ));
            o.push_str(&input(
                "editor",
                "tags",
                "Tags (comma separated)",
                &json!(
                    list(&p["tags"])
                        .iter()
                        .map(text)
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
                "text",
                "client-a, priority",
            ));
            o.push_str(&textarea(
                "editor",
                "notes",
                "Notes",
                &p["notes"],
                3,
                "Notes about this profile…",
            ));
            o.push_str(&parity::profile_metadata(a, ed));
            o.push_str(&hint("Use the tabs above to adjust Proxy, Timezone, Extensions, Bookmarks, Geolocation, Cookies, and Advanced hardware settings."));
        }
        "proxy" => {
            let has_proxy = p["proxy"].is_object();
            o.push_str(r#"<div class="gl-proxy-mode-row"><div class="gl-proxy-pills" role="group" aria-label="Proxy mode">"#);
            o.push_str(&button(
                if has_proxy { "noop" } else { "toggle-proxy" },
                "",
                "Your proxy",
                if has_proxy { "on" } else { "" },
                false,
            ));
            o.push_str(&button(
                if has_proxy { "toggle-proxy" } else { "noop" },
                "",
                "Without proxy",
                if !has_proxy { "on" } else { "" },
                false,
            ));
            o.push_str("</div>");
            o.push_str(&button(
                "paste-proxy",
                "",
                &icon_at("clone", 14),
                "gl-proxy-paste",
                false,
            ).replacen("<button ", r#"<button title="Paste proxy string (host:port:user:pass)" aria-label="Paste proxy" "#, 1));
            o.push_str("</div>");
            if p["proxy"].is_object() {
                if !a.pool.is_empty() {
                    let pick = a.pool.iter().find(|x| {
                        x["host"] == p["proxy"]["host"]
                            && text(&x["port"]) == text(&p["proxy"]["port"])
                    });
                    let mut options = vec![(String::new(), "— manual entry —".into())];
                    options.extend(a.pool.iter().map(|x| {
                        (
                            s(x, "id").into(),
                            format!(
                                "{}:{} · {}",
                                s(x, "host"),
                                text(&x["port"]),
                                s(x, "country")
                            ),
                        )
                    }));
                    o.push_str(&select(
                        "form",
                        "poolPick",
                        "Saved proxy",
                        &pick.map(|p| p["id"].clone()).unwrap_or(Value::Null),
                        options,
                        false,
                    ));
                }
                let mut countries = COUNTRIES.to_vec();
                let country = s(&p["proxy"], "country");
                if !country.is_empty() && !countries.contains(&country) {
                    countries.insert(0, country);
                }
                o.push_str(&row(select(
                    "editor",
                    "proxy.type",
                    "Proxy type",
                    &p["proxy"]["type"],
                    opts(&["HTTP", "HTTPS", "SOCKS5"]),
                    false,
                ) + &select(
                    "editor",
                    "proxy.country",
                    "Country",
                    &p["proxy"]["country"],
                    opts(&countries),
                    false,
                )));
                o.push_str(&row(input(
                    "editor",
                    "proxy.host",
                    "Host",
                    &p["proxy"]["host"],
                    "text",
                    "host.proxy.io",
                ) + &input(
                    "editor",
                    "proxy.port",
                    "Port",
                    &p["proxy"]["port"],
                    "text",
                    "8080",
                )));
                o.push_str(&row(input(
                    "editor",
                    "proxy.user",
                    "Username",
                    &p["proxy"]["user"],
                    "text",
                    "",
                ) + &input(
                    "editor",
                    "proxy.pass",
                    "Password",
                    &p["proxy"]["pass"],
                    "password",
                    "",
                )));
                o.push_str(r#"<div class="gl-inline-actions">"#);
                for (k, l) in [("proxy-test", "Check proxy"), ("dns", "DNS leak test")] {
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
            } else {
                o.push_str(&hint(
                    "Without proxy — this profile connects directly using your local IP address.",
                ));
            }
        }
        "timezone" => {
            o.push_str(&section("Timezone & Language"));
            let (zones, valid) = parity::browser_zones(s(p, "timezone"));
            o.push_str(&timezone(p, &zones, valid));
            o.push_str(
                r#"<div class="gl-switch-row"><span>Fill language based on external IP</span>"#,
            );
            o.push_str(&ip_switch(p, "languages"));
            o.push_str("</div>");
            o.push_str(&select(
                "editor",
                "locale",
                "Locale & languages",
                &p["locale"],
                LOCALES.map(|(v, _)| (v.into(), v.into())).to_vec(),
                strings(&p["ipBased"]).contains(&"languages".into()),
            ));
            let _ = write!(
                o,
                r#"<div class="ps-lang-preview"><span>Accept-Language</span><code>{}</code></div>"#,
                escape(&accept_language(s(p, "locale")))
            );
        }
        "extensions" => {
            o.push_str(&section("Profile Extensions"));
            o.push_str(&textarea(
                "editor",
                "extensions",
                "Unpacked extension folders (one per line)",
                &p["extensions"],
                6,
                "C:\\tools\\metamask\n/home/me/ext/ublock",
            ));
            o.push_str(&hint(
                "Manage shared extensions in the Extensions view from the left sidebar.",
            ));
        }
        "bookmarks" => {
            o.push_str(&section("Bookmarks bar"));
            o.push_str(&textarea(
                "editor",
                "bookmarks",
                "One per line — “Name | https://url”, or just the URL",
                &p["bookmarks"],
                10,
                "Gmail | https://mail.google.com\nhttps://github.com",
            ));
            o.push_str(&hint("Merged into this profile's Chromium bookmarks before launch. Existing browser bookmarks stay intact."));
        }
        "geolocation" => {
            o.push_str(&section("Geolocation"));
            o.push_str(
                r#"<div class="gl-switch-row"><span>Fill geolocation based on external IP</span>"#,
            );
            o.push_str(&ip_switch(p, "geolocation"));
            o.push_str("</div>");
            o.push_str(&seg(
                "editor",
                "geo",
                "Permission mode",
                if s(p, "geo").is_empty() {
                    "Prompt"
                } else {
                    s(p, "geo")
                },
                &["Prompt", "Allow", "Block"],
            ));
            let acc = p["geoAccuracy"].as_u64().unwrap_or(50).clamp(10, 100);
            let _ = write!(
                o,
                r#"<div class="ps-field"><label class="ps-flabel" for="editor-geoAccuracy">Accuracy ({acc} m)</label><input id="editor-geoAccuracy" class="ps-geo-slider" type="range" min="10" max="100" step="5" value="{acc}" data-scope="editor" data-field="geoAccuracy"></div>"#
            );
        }
        "cookies" => {
            o.push_str(&section("Session cookies"));
            if a.live() && p["_new"] != true {
                o.push_str(r#"<div class="gl-inline-actions">"#);
                for (format, label) in [
                    ("json", "Export cookies (JSON)"),
                    ("netscape", "Export cookies (Netscape)"),
                ] {
                    o.push_str(&button(
                        "export-cookies",
                        format,
                        label,
                        "ps-btn ghost sm",
                        a.busy,
                    ));
                }
                o.push_str(&button(
                    "import-cookies",
                    "",
                    "Import cookies",
                    "ps-btn ghost sm",
                    a.busy,
                ));
                o.push_str(&toggle(
                    "replace-cookies",
                    "",
                    "Replace existing",
                    a.form["replaceCookies"] == true,
                    false,
                ));
                o.push_str("</div>");
                o.push_str(&hint("Accepts Cookie-Editor / EditThisCookie JSON, Playwright storage state, and Netscape cookies.txt. Stop the profile before importing."));
            } else {
                o.push_str(&hint(
                    "Save this profile first and connect the engine to import or export cookies.",
                ));
            }
            o.push_str(&section("Persistence between launches"));
            o.push_str(&keep(
                p,
                "clearOnStart",
                &[
                    ("cookies", "Cookies"),
                    ("localStorage", "Local storage"),
                    ("indexedDb", "IndexedDB"),
                    ("sessions", "Open tabs"),
                    ("history", "History"),
                    ("passwords", "Saved passwords"),
                    ("extensionData", "Extension data"),
                    ("bookmarks", "Bookmarks"),
                ],
            ));
        }
        "advanced" => {
            if owns_identity(s(p, "engine")) {
                o.push_str(&hint("Camoufox builds its own Firefox fingerprint from a persisted seed. Values below are stored for Chromium engines."));
            }
            o.push_str(&section("Hardware"));
            let mut resolutions = vec![s(p, "screen")];
            resolutions.extend(screens(s(p, "os")));
            o.push_str(&row(select(
                "editor",
                "screen",
                "Screen resolution",
                &p["screen"],
                current_options(&p["screen"], opts(&resolutions)),
                false,
            ) + &select(
                "editor",
                "cores",
                "CPU cores",
                &p["cores"],
                current_options(
                    &p["cores"],
                    cores(s(p, "os"))
                        .iter()
                        .map(|v| (v.to_string(), v.to_string()))
                        .collect(),
                ),
                false,
            ) + &select(
                "editor",
                "memory",
                "Memory (GB)",
                &p["memory"],
                current_options(
                    &p["memory"],
                    ram(s(p, "os"))
                        .iter()
                        .map(|v| (v.to_string(), v.to_string()))
                        .collect(),
                ),
                false,
            )));
            let mut gpu = vec![s(p, "webglRenderer")];
            gpu.extend(gpus(s(p, "os")));
            o.push_str(&select(
                "editor",
                "webglRenderer",
                "WebGL renderer (GPU)",
                &p["webglRenderer"],
                current_options(&p["webglRenderer"], opts(&gpu)),
                false,
            ));
            o.push_str(
                &input(
                    "editor",
                    "webglVendor",
                    "WebGL vendor",
                    &p["webglVendor"],
                    "text",
                    "Google Inc. (NVIDIA)",
                )
                .replace(
                    "id=\"editor-webglVendor\"",
                    "id=\"editor-webglVendor\" list=\"numera-webgl-vendors\"",
                ),
            );
            o.push_str(r#"<datalist id="numera-webgl-vendors"><option value="Google Inc. (NVIDIA)"></option><option value="Google Inc. (AMD)"></option><option value="Google Inc. (Intel)"></option><option value="Google Inc. (Apple)"></option><option value="Google Inc. (Qualcomm)"></option><option value="Google Inc. (ARM)"></option></datalist>"#);
            o.push_str(&section("Masking & Noise"));
            for (k, l, options, default) in [
                ("canvas", "Canvas", vec!["Noise", "Block", "Real"], "Noise"),
                (
                    "webrtc",
                    "WebRTC",
                    vec!["Altered", "Disabled", "Real"],
                    "Altered",
                ),
                ("audio", "Audio context", vec!["Noise", "Real"], "Noise"),
                ("fonts", "Fonts", vec!["Masked", "Real"], "Masked"),
                (
                    "clientRects",
                    "Client rects",
                    vec!["Noise", "Real"],
                    "Noise",
                ),
                ("webglImage", "WebGL image", vec!["Noise", "Real"], "Noise"),
                (
                    "mediaDevices",
                    "Media devices",
                    vec!["Masked", "Real"],
                    "Masked",
                ),
            ] {
                o.push_str(&seg(
                    "editor",
                    k,
                    l,
                    if s(p, k).is_empty() { default } else { s(p, k) },
                    &options,
                ));
            }
            if !s(p, "fonts").eq_ignore_ascii_case("real") {
                o.push_str(&textarea(
                    "editor",
                    "fontList",
                    "Font list (one per line)",
                    &p["fontList"],
                    5,
                    "Leave empty to use the OS default set",
                ));
                o.push_str(&hint(&format!(
                    "Typical {} fonts: {}",
                    s(p, "os"),
                    font_hints(s(p, "os")).join(", ")
                )));
            }
            o.push_str(&section("Network identity & Navigator"));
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
            o.push_str(&row(input(
                "editor",
                "mediaVideo",
                "Cameras",
                &p["mediaVideo"],
                "number",
                "",
            ) + &input(
                "editor",
                "mediaAudio",
                "Microphones",
                &p["mediaAudio"],
                "number",
                "",
            ) + &input(
                "editor",
                "mediaSpeakers",
                "Speakers",
                &p["mediaSpeakers"],
                "number",
                "",
            )));
            o.push_str(r#"<div class="ps-field" role="group" aria-label="Do Not Track"><span class="ps-flabel">Do Not Track</span>"#);
            o.push_str(&toggle(
                "dnt",
                "",
                if p["dnt"] == true { "On" } else { "Off" },
                p["dnt"] == true,
                false,
            ));
            o.push_str("</div>");
            o.push_str(&section("Launch & DNS"));
            o.push_str(&textarea(
                "editor",
                "startupUrls",
                "Startup URLs (one per line)",
                &p["startupUrls"],
                2,
                "https://example.org",
            ));
            o.push_str(&textarea(
                "editor",
                "launchArgs",
                "Extra Chromium arguments (one per line)",
                &p["launchArgs"],
                2,
                "--mute-audio",
            ));
            o.push_str(&keep(
                p,
                "switchedOff",
                &[
                    ("googleServices", "Google services"),
                    ("systemExtensions", "Built-in Chromium extensions"),
                ],
            ));
            o.push_str(&select(
                "editor",
                "dns",
                "DNS resolver",
                &if ["", "1.1.1.1", "8.8.8.8", "9.9.9.9", "94.140.14.14"].contains(&s(p, "dns")) {
                    p["dns"].clone()
                } else {
                    json!("custom")
                },
                vec![
                    ("".into(), "System default".into()),
                    ("1.1.1.1".into(), "Cloudflare — 1.1.1.1".into()),
                    ("8.8.8.8".into(), "Google — 8.8.8.8".into()),
                    ("9.9.9.9".into(), "Quad9 — 9.9.9.9".into()),
                    ("94.140.14.14".into(), "AdGuard — 94.140.14.14".into()),
                    ("custom".into(), "Custom DoH endpoint…".into()),
                ],
                false,
            ));
            if !["", "1.1.1.1", "8.8.8.8", "9.9.9.9", "94.140.14.14"].contains(&s(p, "dns")) {
                o.push_str(&input(
                    "editor",
                    "dns",
                    "DoH endpoint URL",
                    &p["dns"],
                    "text",
                    "https://doh.example.net/dns-query",
                ));
            }
            o.push_str(&section("Warm-up"));
            o.push_str(&select(
                "form",
                "preset",
                "Vertical (sites to browse)",
                &a.form["preset"],
                PRESETS.map(|(v, l)| (v.into(), l.into())).to_vec(),
                false,
            ));
            o.push_str(r#"<div class="gl-inline-actions">"#);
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
            o.push_str(&section("Trust check"));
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
            o.push_str(&parity::profile_metadata(a, ed));
        }
        _ => {}
    }
    o
}
