use super::*;

#[derive(Clone, Debug)]
pub struct Toast {
    pub id: u64,
    pub text: String,
    pub error: bool,
    pub expires: f64,
}

#[derive(Clone, Debug)]
pub struct ScraplingExtraction {
    pub job_id: String,
    pub cancel_pending: bool,
    pub cancel_requested: bool,
}

#[derive(Clone, Debug)]
pub struct App {
    pub mode: String,
    pub auth_error: String,
    pub startup_reconnect: bool,
    pub ip_checks: BTreeMap<String, Value>,
    pub release_status: Value,
    pub release_preferences: Value,
    pub release_preferences_error: bool,
    pub mcp_bridge_command: Option<String>,
    pub profiles: Vec<Value>,
    pub config: Value,
    pub engines: Value,
    pub view: String,
    pub view_error: Option<String>,
    pub settings_tab: String,
    pub profile_tab: String,
    pub trash: Vec<Value>,
    pub trash_loading: bool,
    pub trash_error: String,
    pub audits: BTreeMap<String, Value>,
    pub audit_target: String,
    pub search_results: Option<Value>,
    pub search_query_sent: String,
    pub cache_inventory: Value,
    pub cache_busy: bool,
    pub cache_error: String,
    pub folder: String,
    pub query: String,
    pub filters: BTreeMap<String, String>,
    pub selected: BTreeSet<String>,
    pub page: usize,
    pub filter_open: bool,
    pub columns_open: bool,
    pub profiles_more_open: bool,
    pub profile_columns: Vec<String>,
    pub editor: Option<Editor>,
    pub editor_session: u64,
    pub modal: String,
    pub form: Value,
    pub batch: Batch,
    pub batch_progress: usize,
    pub pool: Vec<Value>,
    pub pool_selected: BTreeSet<String>,
    pub pool_tab: String,
    pub health: Value,
    pub tokens: Value,
    pub minted: Value,
    pub extensions: Vec<Value>,
    pub icons: BTreeMap<String, String>,
    pub connections: BTreeMap<String, Value>,
    pub theme: String,
    pub theme_pref: String,
    pub sidebar_collapsed: bool,
    pub drawer_profile: String,
    pub drawer_sections: BTreeSet<String>,
    pub row_menu_profile: String,
    pub quick_proxy_profile: String,
    pub editing_note_profile: String,
    pub show_proxy_pass: bool,
    pub add_menu_open: bool,
    pub busy: bool,
    pub fleet_stop: Option<bool>,
    pub fleet_stop_failures: Vec<(String, String)>,
    pub scrapling: Result<Value, String>,
    pub scrapling_preview: Result<Value, String>,
    pub scrapling_extraction: Option<ScraplingExtraction>,
    pub scrapling_tools: Result<Value, String>,
    pub scrapling_tool_selected: String,
    pub scrapling_tool_args: String,
    pub scrapling_tool_output: Result<Value, String>,
    pub scrapling_tool_busy: bool,
    pub core_v2: Result<Value, String>,
    pub workflow_defs: Result<Value, String>,
    pub workflow_runs: Result<Value, String>,
    pub workflow_result: Value,
    pub workflow_results: BTreeMap<String, Result<Value, String>>,
    pub owned_pages: BTreeMap<String, Result<Vec<Value>, String>>,
    pub parity_form: Value,
    pub message: String,
    pub message_error: bool,
    pub toasts: Vec<Toast>,
    pub next_toast: u64,
    pub command: String,
    pub command_index: usize,
    pub cloak: Value,
    pub cloak_approved: bool,
    pub update_bridge: Option<crate::updates::Bridge>,
    pub update: Value,
    pub update_approval: Value,
    pub update_error: String,
    pub update_busy: bool,
    pub dismissed: String,
    pub reveal: BTreeSet<String>,
    pub rename: String,
    pub schedule: Value,
}
impl Default for App {
    fn default() -> Self {
        Self {
            mode: "connecting".into(),
            auth_error: String::new(),
            startup_reconnect: true,
            ip_checks: BTreeMap::new(),
            release_status: Value::Null,
            release_preferences: Value::Null,
            release_preferences_error: false,
            mcp_bridge_command: None,
            profiles: demo_profiles(),
            config: json!({"folders":["Facebook Ads","Amazon Stores","Crypto","QA Testing"]}),
            engines: json!({}),
            view: "profiles".into(),
            view_error: None,
            settings_tab: String::new(),
            profile_tab: "active".into(),
            trash: vec![],
            trash_loading: false,
            trash_error: String::new(),
            audits: BTreeMap::new(),
            audit_target: String::new(),
            search_results: None,
            search_query_sent: String::new(),
            cache_inventory: Value::Null,
            cache_busy: false,
            cache_error: String::new(),
            folder: "All profiles".into(),
            query: String::new(),
            filters: BTreeMap::new(),
            selected: BTreeSet::new(),
            page: 0,
            filter_open: false,
            columns_open: false,
            profiles_more_open: false,
            profile_columns: vec![],
            editor: None,
            editor_session: 0,
            modal: String::new(),
            form: json!({}),
            batch: Batch::default(),
            batch_progress: 0,
            pool: vec![],
            pool_selected: BTreeSet::new(),
            pool_tab: "all".into(),
            health: json!({}),
            tokens: json!({}),
            minted: Value::Null,
            extensions: vec![],
            icons: BTreeMap::new(),
            connections: BTreeMap::new(),
            theme: "light".into(),
            theme_pref: "system".into(),
            sidebar_collapsed: false,
            drawer_profile: String::new(),
            drawer_sections: BTreeSet::new(),
            row_menu_profile: String::new(),
            quick_proxy_profile: String::new(),
            editing_note_profile: String::new(),
            show_proxy_pass: false,
            add_menu_open: false,
            busy: false,
            fleet_stop: None,
            fleet_stop_failures: vec![],
            scrapling: Ok(Value::Null),
            scrapling_preview: Ok(Value::Null),
            scrapling_extraction: None,
            scrapling_tools: Ok(Value::Null),
            scrapling_tool_selected: "make_request".into(),
            scrapling_tool_args: r#"{"url":"https://example.org"}"#.into(),
            scrapling_tool_output: Ok(Value::Null),
            scrapling_tool_busy: false,
            core_v2: Ok(Value::Null),
            workflow_defs: Ok(Value::Null),
            workflow_runs: Ok(Value::Null),
            workflow_result: Value::Null,
            workflow_results: BTreeMap::new(),
            owned_pages: BTreeMap::new(),
            parity_form: json!({}),
            message: String::new(),
            message_error: false,
            toasts: vec![],
            next_toast: 0,
            command: String::new(),
            command_index: 0,
            cloak: Value::Null,
            cloak_approved: false,
            update_bridge: None,
            update: Value::Null,
            update_approval: Value::Null,
            update_error: String::new(),
            update_busy: false,
            dismissed: String::new(),
            reveal: BTreeSet::new(),
            rename: String::new(),
            schedule: Value::Null,
        }
    }
}
pub fn workflow_page_key(workflow: &str, profile: &str) -> String {
    let safe = |value: &str| {
        value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-'))
    };
    if !(safe(workflow) && safe(profile)) {
        return String::new();
    }
    format!("run_page_{}_{workflow}_{profile}", workflow.len())
}

impl App {
    pub fn chromium_profile(&self, id: &str) -> bool {
        self.profiles
            .iter()
            .find(|p| p["id"] == id)
            .is_some_and(|p| {
                let engine = s(p, "engine");
                matches!(
                    if engine.is_empty() {
                        self.default_engine()
                    } else {
                        engine
                    },
                    "playwright" | "patchright" | "cloak"
                )
            })
    }

    pub fn owned_page(&self, profile: &str, page_ref: &str) -> Option<&Value> {
        self.owned_pages
            .get(profile)?
            .as_ref()
            .ok()?
            .iter()
            .find(|p| p["page_ref"] == page_ref)
    }

    pub fn commit_profile(&mut self, mut saved: Value) {
        saved["_new"] = json!(false);
        if let Some(index) = self.profiles.iter().position(|p| p["id"] == saved["id"]) {
            self.profiles[index] = saved;
        } else {
            self.profiles.push(saved);
        }
        self.editor = None;
    }
    pub fn bulk_result(
        &mut self,
        verb: &str,
        results: &[(String, Result<(), String>)],
        skipped: usize,
    ) {
        let failed: Vec<_> = results
            .iter()
            .filter(|(_, result)| result.is_err())
            .collect();
        self.selected = failed.iter().map(|(id, _)| id.clone()).collect();
        self.busy = false;
        let note = if skipped > 0 {
            format!(" {skipped} already running.")
        } else {
            String::new()
        };
        self.say(
            if failed.is_empty() {
                format!("{verb} {} profile(s).{note}", results.len())
            } else {
                format!(
                    "{verb} {} of {}. {} failed: {}.{note}",
                    results.len() - failed.len(),
                    results.len(),
                    failed.len(),
                    failed
                        .first()
                        .and_then(|(_, r)| r.as_ref().err())
                        .map_or("No details", String::as_str)
                )
            },
            !failed.is_empty(),
        );
    }
    pub fn cloak_reviewed(&mut self, offer: Value) {
        self.cloak = offer;
        self.cloak_approved = false;
    }
    pub fn begin_cloak(&mut self) -> Option<Value> {
        if self.busy
            || !self.live()
            || !self.cloak_approved
            || self.cloak["available"] != true
            || self.cloak["installed"] == true
            || s(&self.cloak, "offer_id").is_empty()
        {
            return None;
        }
        self.cloak_approved = false;
        self.busy = true;
        Some(json!({"offer_id": self.cloak["offer_id"], "approve": true}))
    }
    pub fn finish_cloak(&mut self, result: Result<Value, String>) {
        self.busy = false;
        match result {
            Ok(result) => {
                self.cloak["installed"] = json!(true);
                self.say(
                    format!("Approved browser acquired: {}.", s(&result, "version")),
                    false,
                );
            }
            Err(error) => {
                self.cloak = Value::Null;
                self.say(error, true);
            }
        }
    }
    pub fn live(&self) -> bool {
        self.mode == "live"
    }
    pub fn default_engine(&self) -> &str {
        s(&self.config, "default_engine")
    }
    pub fn folders(&self) -> Vec<String> {
        let mut out = strings(&self.config["folders"]);
        for p in &self.profiles {
            let f = s(p, "folder");
            if !f.is_empty() && !out.contains(&f.to_owned()) {
                out.push(f.into());
            }
        }
        out
    }
    pub fn selected_profiles(&self) -> Vec<Value> {
        self.selected
            .iter()
            .filter_map(|id| self.profiles.iter().find(|p| s(p, "id") == id))
            .cloned()
            .collect()
    }
    pub fn filtered(&self) -> Vec<&Value> {
        let q = self.query.trim().to_lowercase();
        let has_query = !q.is_empty();
        self.profiles
            .iter()
            .filter(|p| {
                if self.folder != "All profiles" && s(p, "folder") != self.folder {
                    return false;
                }
                if has_query {
                    let name_hit = s(p, "name").to_lowercase().contains(&q);
                    let tag_hit = !name_hit
                        && p["tags"].as_array().is_some_and(|tags| {
                            tags.iter()
                                .filter_map(Value::as_str)
                                .any(|t| t.to_lowercase().contains(&q))
                        });
                    if !name_hit && !tag_hit {
                        return false;
                    }
                }
                self.filters.iter().all(|(k, v)| {
                    v.is_empty()
                        || match k.as_str() {
                            "proxy" => {
                                if v == "with" {
                                    p["proxy"].is_object()
                                } else {
                                    !p["proxy"].is_object()
                                }
                            }
                            "engine" => {
                                let e = s(p, "engine");
                                (if e.is_empty() { "playwright" } else { e }) == v
                            }
                            "tag" => p["tags"]
                                .as_array()
                                .is_some_and(|tags| tags.iter().any(|t| t.as_str() == Some(v))),
                            _ => s(p, k) == v,
                        }
                })
            })
            .collect()
    }
    pub fn toggle_all(&mut self) {
        let ids = self
            .filtered()
            .iter()
            .map(|p| s(p, "id").to_owned())
            .collect::<Vec<_>>();
        let all = !ids.is_empty() && ids.iter().all(|id| self.selected.contains(id));
        for id in ids {
            if all {
                self.selected.remove(&id);
            } else {
                self.selected.insert(id);
            }
        }
    }
    pub fn say(&mut self, msg: impl Into<String>, error: bool) {
        self.message = msg.into();
        self.message_error = error;
        self.next_toast += 1;
        #[cfg(target_arch = "wasm32")]
        let expires = js_sys::Date::now() + 3800.;
        #[cfg(not(target_arch = "wasm32"))]
        let expires = f64::INFINITY;
        self.toasts.push(Toast {
            id: self.next_toast,
            text: self.message.clone(),
            error,
            expires,
        });
    }
    pub fn toggle_set(set: &mut BTreeSet<String>, key: String) {
        if !set.remove(&key) {
            set.insert(key);
        }
    }
    pub fn poll_every(&self) -> u32 {
        if self.profiles.len() > 500 {
            12000
        } else {
            3000
        }
    }
    pub fn can_poll(&self) -> bool {
        self.live() && self.editor.is_none() && !["bulk", "sync"].contains(&self.modal.as_str())
    }
    pub fn open_editor(&mut self, p: Value) {
        self.editor_session = self.editor_session.wrapping_add(1);
        self.editor = Some(Editor::new(p));
        self.schedule = Value::Null;
        self.form["preset"] = json!("general");
        self.form["replaceCookies"] = json!(false);
    }
    pub fn startup_failed(&mut self, message: &str, location: &str) {
        self.mode = "startup-error".into();
        self.auth_error = message
            .chars()
            .filter(|c| *c == '\n' || *c == '\t' || !c.is_control())
            .take(16384)
            .collect();
        self.startup_reconnect = url::Url::parse(location).is_ok_and(|url| {
            matches!(url.scheme(), "http" | "https")
                && url.host_str().is_some_and(|host| host != "tauri.localhost")
        });
    }
    pub fn editor_matches(&self, session: u64, id: &str) -> bool {
        self.editor_session == session
            && self
                .editor
                .as_ref()
                .is_some_and(|ed| s(&ed.draft, "id") == id)
    }
    pub fn launch_ids(&self) -> Vec<String> {
        self.selected_profiles()
            .iter()
            .filter(|p| s(p, "status") != "running")
            .map(|p| s(p, "id").to_owned())
            .collect()
    }
    pub fn set_config(&mut self, c: Value) {
        self.config = c;
    }
    pub fn adopt_token(&self, old: &str, made: &Value) -> String {
        if list(&self.tokens["tokens"]).is_empty() && self.tokens["envToken"] != true {
            s(made, "token").into()
        } else {
            old.into()
        }
    }
    pub fn commands(&self) -> Vec<(String, String, String)> {
        let query = self.command.trim().to_lowercase();
        let mut local = VIEWS
            .iter()
            .map(|(v, l)| (format!("Go to {l}"), "nav".into(), v.to_string()))
            .collect::<Vec<_>>();
        local.push(("Open Trash".into(), "profile-tab".into(), "trash".into()));
        local.push(("Clean stale caches".into(), "nav".into(), "settings".into()));
        local.push(("New profile".into(), "new".into(), String::new()));
        local.push((
            "Toggle light / dark theme".into(),
            "theme".into(),
            String::new(),
        ));
        for p in self.profiles.iter().take(150) {
            local.push((
                format!("Open {}", text(&p["name"])),
                "edit".into(),
                s(p, "id").into(),
            ));
            local.push((
                format!("Audit {}", text(&p["name"])),
                "audit-profile".into(),
                s(p, "id").into(),
            ));
            local.push((
                format!(
                    "{} {}",
                    if s(p, "status") == "running" {
                        "Stop"
                    } else {
                        "Launch"
                    },
                    text(&p["name"])
                ),
                "run".into(),
                s(p, "id").into(),
            ));
        }
        let mut out: Vec<(String, String, String)> = local
            .into_iter()
            .filter(|c| query.is_empty() || c.0.to_lowercase().contains(&query))
            .collect();
        if let Some(remote) = &self.search_results
            && !query.is_empty()
            && self.search_query_sent.trim().eq_ignore_ascii_case(&query)
        {
            for cmd in list(&remote["commands"]) {
                let id = s(&cmd, "id");
                let label = s(&cmd, "label");
                if !label.is_empty() && !id.is_empty() {
                    let (act, arg) = if let Some(v) = id.strip_prefix("nav:") {
                        ("nav".to_string(), v.to_string())
                    } else if id == "new-profile" {
                        ("new".to_string(), String::new())
                    } else if id == "toggle-theme" {
                        ("theme".to_string(), String::new())
                    } else if id == "open-trash" {
                        ("profile-tab".to_string(), "trash".to_string())
                    } else {
                        ("command-remote".to_string(), id.to_string())
                    };
                    if !out.iter().any(|existing| existing.0 == label) {
                        out.push((label.to_string(), act, arg));
                    }
                }
            }
            for p in list(&remote["profiles"]) {
                let id = s(&p, "id");
                let name = text(&p["name"]);
                if !id.is_empty() && !name.is_empty() {
                    let open_label = format!("Open {name}");
                    if !out.iter().any(|existing| existing.0 == open_label) {
                        out.push((open_label, "edit".into(), id.into()));
                    }
                    let audit_label = format!("Audit {name}");
                    if !out.iter().any(|existing| existing.0 == audit_label) {
                        out.push((audit_label, "audit-profile".into(), id.into()));
                    }
                }
            }
            for px in list(&remote["proxies"]) {
                let label = if !s(&px, "label").is_empty() {
                    s(&px, "label").to_string()
                } else {
                    s(&px, "host").to_string()
                };
                if !label.is_empty() {
                    let proxy_label = format!("Proxy: {label}");
                    if !out.iter().any(|existing| existing.0 == proxy_label) {
                        out.push((proxy_label, "nav".into(), "proxies".into()));
                    }
                }
            }
        }
        out.truncate(40);
        out
    }
    pub fn audit_for(&self, p: &Value) -> Value {
        let id = s(p, "id");
        if let Some(cached) = self.audits.get(id)
            && cached["score"].is_number()
        {
            return cached.clone();
        }
        local_audit(p)
    }
}

pub fn local_audit(p: &Value) -> Value {
    let mut score: i32 = 100;
    let mut findings = Vec::<Value>::new();
    let os = s(p, "os");
    if !owns_identity(s(p, "engine")) {
        if !webgl_plausible(os, s(p, "webglRenderer")) {
            score -= 25;
            findings.push(json!({
                "code": "webgl_os_mismatch",
                "severity": "error",
                "field": "webglRenderer",
                "message": format!("GPU renderer does not match {os}."),
                "suggestion": format!("Pick a standard {os} WebGL renderer in the profile editor.")
            }));
        }
        if !screen_plausible(os, s(p, "screen")) {
            score -= 15;
            findings.push(json!({
                "code": "screen_os_unusual",
                "severity": "warn",
                "field": "screen",
                "message": format!("Screen resolution is unusual for {os}."),
                "suggestion": format!("Use a common {os} resolution such as {}.", screens(os)[0])
            }));
        }
        let c = number(p, "cores");
        if c != 0 && !(2..=128).contains(&c) {
            score -= 15;
            findings.push(json!({
                "code": "cores_atypical",
                "severity": "warn",
                "field": "cores",
                "message": format!("CPU core count ({c}) is atypical for {os}."),
                "suggestion": "Set CPU cores to a typical value between 4 and 16."
            }));
        }
    }
    if !s(p, "locale").is_empty()
        && !s(p, "timezone").is_empty()
        && zone(s(p, "locale")) != s(p, "timezone")
    {
        score -= 20;
        findings.push(json!({
            "code": "timezone_locale_mismatch",
            "severity": "warn",
            "field": "timezone",
            "message": "Timezone does not match the selected locale.",
            "suggestion": "Align the timezone with the profile locale or enable IP-based timezone."
        }));
    }
    let c = s(&p["proxy"], "country");
    if (COUNTRIES.contains(&c) || c == "UK") && country_locale(c) != s(p, "locale") {
        score -= 15;
        findings.push(json!({
            "code": "locale_proxy_mismatch",
            "severity": "warn",
            "field": "locale",
            "message": format!("Locale differs from proxy country ({c})."),
            "suggestion": format!("Switch locale to {} to match the proxy exit country.", country_locale(c))
        }));
    }
    if !p["proxy"].is_object() {
        findings.push(json!({
            "code": "no_proxy",
            "severity": "info",
            "field": "proxy",
            "message": "No proxy is assigned; browser traffic uses your direct IP.",
            "suggestion": "Attach a proxy if you want isolated network identity."
        }));
    }
    let score = score.clamp(0, 100) as u64;
    let grade = if score >= 85 {
        "good"
    } else if score >= 60 {
        "warn"
    } else {
        "risk"
    };
    json!({
        "profile_id": s(p, "id"),
        "score": score,
        "grade": grade,
        "findings": findings,
        "checked_at": ""
    })
}
