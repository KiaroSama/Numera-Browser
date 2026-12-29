use super::*;

pub fn render_tab(a: &App, ed: &Editor, tab: &str, camoufox: bool, mobile: bool) -> String {
    let p = &ed.draft;
    let mut o = String::with_capacity(3072);
    match tab {
        "overview" => {
            let active_preset = os_preset_for(p);
            o.push_str(
                r#"<div class="ps-field"><span class="ps-flabel">Operating System</span><div class="ps-seg gl-os-pills" role="group" aria-label="Operating System">"#,
            );
            for (id, label, base_os) in OS_PRESETS {
                let short = if id == "mac-arm" { "Mac ARM" } else { label };
                let disabled = camoufox && base_os == "Android";
                o.push_str(&button(
                    "pick",
                    &format!("editor|osPreset|{id}"),
                    short,
                    if active_preset == id { "on" } else { "" },
                    disabled,
                ));
            }
            o.push_str("</div></div>");
            o.push_str(
                r#"<p class="gl-overview-hint">It's recommended to use the same operating system as yours to make the fingerprint more consistent and reliable.</p>"#,
            );
            if active_preset == "mac-arm" {
                let cur_gen = if s(p, "osVersion").starts_with('M') {
                    s(p, "osVersion")
                } else {
                    "M1"
                };
                o.push_str(r#"<div class="gl-mac-gen-wrap">"#);
                o.push_str(&select(
                    "editor",
                    "osVersion",
                    "Processor generation",
                    &json!(cur_gen),
                    crate::catalogs::PROCESSOR_GENS
                        .iter()
                        .map(|g| ((*g).into(), (*g).into()))
                        .collect(),
                    false,
                ));
                o.push_str("</div>");
            }
            o.push_str(&button(
                "regen-fingerprint",
                "",
                "New Fingerprint",
                "ps-btn gl-btn-outline-accent",
                false,
            ));
            o.push_str(
                r#"<details class="gl-extra-details"><summary>Launch engine, tags &amp; notes</summary><div class="gl-extra-body">"#,
            );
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
            o.push_str("</div></details>");
            let needs_migration = p["_new"] != true
                && ed.capabilities.as_ref().is_some_and(|res| {
                    res.as_ref().is_ok_and(|c| {
                        c["compatible"] == false || c["migration_status"] == "requires_migration"
                    })
                });
            if needs_migration {
                o.push_str(&parity::profile_metadata(a, ed));
            }
        }
        "proxy" => {
            let has_proxy = p["proxy"].is_object();
            o.push_str(
                r#"<div class="gl-proxy-mode-row"><div class="gl-proxy-pills" role="group" aria-label="Proxy mode">"#,
            );
            o.push_str(&button(
                if has_proxy { "noop" } else { "toggle-proxy" },
                "",
                "Your proxy",
                if has_proxy { "on" } else { "" },
                false,
            ));
            o.push_str(&button(
                if !has_proxy { "noop" } else { "toggle-proxy" },
                "",
                "Without proxy",
                if !has_proxy { "on" } else { "" },
                false,
            ));
            o.push_str(&format!(
                r#"</div><button type="button" class="gl-proxy-paste" data-action="paste-proxy" title="Paste proxy from clipboard" aria-label="Paste proxy from clipboard">{}</button></div>"#,
                icon_at("clipboard", 15)
            ));
            if has_proxy {
                let mut saved_opts = vec![(String::new(), "Select saved proxy".into())];
                for px in &a.pool {
                    let pid = s(px, "id");
                    let label = format!(
                        "{}://{}:{} ({})",
                        s(px, "type").to_lowercase(),
                        s(px, "host"),
                        text(&px["port"]),
                        if s(px, "country").is_empty() {
                            "—"
                        } else {
                            s(px, "country")
                        }
                    );
                    saved_opts.push((pid.into(), label));
                }
                o.push_str(r#"<div class="gl-narrow-field">"#);
                o.push_str(&select(
                    "form",
                    "poolPick",
                    "Choose saved proxy",
                    &Value::Null,
                    saved_opts,
                    a.pool.is_empty(),
                ));
                o.push_str("</div>");
                o.push_str(
                    r#"<hr class="gl-proxy-sep"><div class="gl-subsec">Add or edit proxy</div>"#,
                );
                let cur_type = s(&p["proxy"], "type").to_ascii_uppercase();
                o.push_str(r#"<div class="ps-field"><span class="ps-flabel">Proxy Type, Host and Port</span><div class="gl-proxy-combined">"#);
                o.push_str(
                    r#"<select id="editor-proxy-type" class="ps-in gl-proxy-type" data-scope="editor" data-field="proxy.type" aria-label="Proxy type">"#,
                );
                for (val, label) in [
                    ("HTTP", "HTTP Proxy"),
                    ("SOCKS5", "SOCKS5"),
                    ("SOCKS4", "SOCKS4"),
                    ("HTTPS", "HTTPS"),
                ] {
                    let sel = if cur_type == val || (cur_type.is_empty() && val == "HTTP") {
                        " selected"
                    } else {
                        ""
                    };
                    let _ = write!(o, r#"<option value="{val}"{sel}>{label}</option>"#);
                }
                let _ = write!(
                    o,
                    r#"</select><input id="editor-proxy-host" class="ps-in gl-proxy-host" type="text" data-scope="editor" data-field="proxy.host" value="{}" placeholder="IP Address" aria-label="Proxy host"><input id="editor-proxy-port" class="ps-in gl-proxy-port mono" type="text" data-scope="editor" data-field="proxy.port" value="{}" placeholder="port" aria-label="Proxy port"><button type="button" class="gl-proxy-clear" data-action="clear-proxy" title="Clear proxy fields" aria-label="Clear proxy fields">{}</button></div></div>"#,
                    e(&p["proxy"]["host"]),
                    e(&p["proxy"]["port"]),
                    icon_at("trash", 15)
                );
                o.push_str(r#"<div class="gl-narrow-field">"#);
                o.push_str(&input(
                    "editor",
                    "proxy.user",
                    "Login",
                    &p["proxy"]["user"],
                    "text",
                    "Proxy Username",
                ));
                let _ = write!(
                    o,
                    r#"<div class="ps-field"><label class="ps-flabel" for="editor-proxy-pass">Password</label><div class="gl-pass-wrap"><input id="editor-proxy-pass" class="ps-in mono" type="{}" data-scope="editor" data-field="proxy.pass" value="{}" placeholder="Proxy Password"><button type="button" class="gl-pass-eye" data-action="toggle-pass-vis" aria-label="{}">{}</button></div></div>"#,
                    if a.show_proxy_pass {
                        "text"
                    } else {
                        "password"
                    },
                    e(&p["proxy"]["pass"]),
                    if a.show_proxy_pass {
                        "Hide password"
                    } else {
                        "Show password"
                    },
                    icon_at(if a.show_proxy_pass { "eye-off" } else { "eye" }, 15)
                );
                let mut countries = vec![(String::new(), "Auto / unspecified".into())];
                countries.extend(COUNTRIES.iter().map(|c| ((*c).into(), (*c).into())));
                let cur_co = s(&p["proxy"], "country");
                if !cur_co.is_empty() && !COUNTRIES.contains(&cur_co) {
                    countries.push((cur_co.into(), cur_co.into()));
                }
                o.push_str(&select(
                    "editor",
                    "proxy.country",
                    "Country",
                    &p["proxy"]["country"],
                    countries,
                    false,
                ));
                o.push_str("</div>");
                o.push_str(r#"<div class="gl-inline-actions">"#);
                o.push_str(&button(
                    "probe",
                    "proxy-test",
                    "Check Proxy",
                    "ps-btn primary sm",
                    !a.live() || p["_new"] == true || a.busy,
                ));
                o.push_str(&button(
                    "probe",
                    "dns",
                    "DNS leak test",
                    "ps-btn ghost sm",
                    !a.live() || p["_new"] == true || a.busy,
                ));
                o.push_str("</div>");
                o.push_str(&probe(&ed.probe));
            } else {
                o.push_str(&hint(
                    "Without proxy — this profile connects directly using your local IP address.",
                ));
            }
        }
        "timezone" => {
            let (zones, valid) = parity::browser_zones(s(p, "timezone"));
            o.push_str(&timezone(p, &zones, valid));
        }
        "extensions" => {
            let lines: Vec<String> = s(p, "extensions")
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty())
                .map(str::to_owned)
                .collect();
            let open = p["_extEditOpen"] == true || !lines.is_empty();
            o.push_str(&button(
                "toggle-ext-editor",
                "",
                "Add extensions",
                "ps-btn primary sm",
                false,
            ));
            if !lines.is_empty() {
                o.push_str(r#"<div class="gl-ext-chips">"#);
                for (idx, line) in lines.iter().enumerate() {
                    let short = line.rsplit(['\\', '/']).next().unwrap_or(line);
                    let _ = write!(
                        o,
                        r#"<span class="gl-ext-chip" title="{}">{}<button type="button" data-action="remove-ext-line" data-id="{idx}" aria-label="Remove {}">×</button></span>"#,
                        escape(line),
                        escape(short),
                        escape(short)
                    );
                }
                o.push_str("</div>");
            }
            if open {
                o.push_str(r#"<div style="margin-top:14px;max-width:480px">"#);
                o.push_str(&textarea(
                    "editor",
                    "extensions",
                    "Unpacked extension folders (one per line)",
                    &p["extensions"],
                    5,
                    "C:\\tools\\ublock\n/home/me/ext/ublock",
                ));
                o.push_str("</div>");
            } else {
                o.push_str(&hint(
                    "No extensions added yet. Select Add extensions to attach unpacked folders.",
                ));
            }
        }
        "bookmarks" => {
            o.push_str(r#"<div style="max-width:480px">"#);
            o.push_str(&textarea(
                "editor",
                "bookmarks",
                "Edit Bookmarks",
                &p["bookmarks"],
                10,
                "Example: Docs | https://example.org",
            ));
            o.push_str(&hint(
                "Enter one bookmark per line as Title | https://url, or just the URL.",
            ));
            o.push_str("</div>");
        }
        "geolocation" => {
            let mode = if s(p, "geo").is_empty() {
                "Prompt"
            } else {
                s(p, "geo")
            };
            let is_block = mode.eq_ignore_ascii_case("block");
            let auto = strings(&p["ipBased"]).contains(&"geolocation".into());
            o.push_str(r#"<div class="gl-pill-info-row"><div class="ps-seg" role="group" aria-label="Geolocation">"#);
            for opt in ["Prompt", "Allow", "Block"] {
                o.push_str(&button(
                    "pick",
                    &format!("editor|geo|{opt}"),
                    opt,
                    if mode.eq_ignore_ascii_case(opt) {
                        "on"
                    } else {
                        ""
                    },
                    false,
                ));
            }
            o.push_str("</div>");
            o.push_str(&info_tip("Prompt asks before sharing location; Allow returns IP or custom coordinates; Block denies access."));
            if !is_block && !auto {
                let _ = write!(
                    o,
                    r#"<span class="gl-warn-ico" title="Manual coordinates may not match your proxy IP">{}</span>"#,
                    icon_at("warning", 15)
                );
            }
            o.push_str("</div>");
            if !is_block {
                let _ = write!(
                    o,
                    r#"<div class="gl-switch-line"><div class="gl-switch-row"><span class="gl-switch-label">Fill geolocation based on the external IP</span>{}</div></div>"#,
                    ip_switch(p, "geolocation")
                );
                if !auto {
                    let acc = p["_geoAccuracy"].as_u64().unwrap_or(100).clamp(10, 100);
                    let zero = json!("0");
                    let lat = if p["_geoLat"].is_null() {
                        &zero
                    } else {
                        &p["_geoLat"]
                    };
                    let lon = if p["_geoLon"].is_null() {
                        &zero
                    } else {
                        &p["_geoLon"]
                    };
                    let _ = write!(
                        o,
                        r#"<div class="gl-narrow-field">{}{}<div class="ps-field"><label class="ps-flabel" for="editor-geoAccuracy">Accuracy (meters) {acc}</label><input id="editor-geoAccuracy" class="gl-acc-slider" type="range" min="10" max="100" step="10" value="{acc}" data-scope="editor" data-field="_geoAccuracy"></div></div>"#,
                        input("editor", "_geoLat", "Latitude", lat, "text", "51.5074"),
                        input("editor", "_geoLon", "Longitude", lon, "text", "-0.1278"),
                    );
                }
            }
        }
        "cookies" => {
            if a.live() && p["_new"] != true {
                o.push_str(r#"<div class="gl-inline-actions gl-cookie-actions">"#);
                o.push_str(&button(
                    "import-cookies",
                    "",
                    "Import Cookies",
                    "ps-btn gl-btn-outline-accent sm",
                    a.busy,
                ));
                for (format, label) in [("json", "Export JSON"), ("netscape", "Export Netscape")] {
                    o.push_str(&button(
                        "export-cookies",
                        format,
                        label,
                        "ps-btn gl-btn-outline-accent sm",
                        a.busy,
                    ));
                }
                o.push_str("</div>");
                o.push_str(&toggle(
                    "replace-cookies",
                    "",
                    "Replace existing cookies on import",
                    a.form["replaceCookies"] == true,
                    false,
                ));
            } else {
                o.push_str(&button(
                    "noop",
                    "",
                    "Import Cookies",
                    "ps-btn gl-btn-outline-accent sm",
                    true,
                ));
                o.push_str(&hint(
                    "Create this profile first to import or export JSON and Netscape cookies.",
                ));
            }
        }
        _ => {}
    }
    o
}
