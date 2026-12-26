use super::*;

pub(crate) struct ScraplingTool {
    pub(crate) name: &'static str,
    pub(crate) category: &'static str,
    pub(crate) description: &'static str,
    pub(crate) default_args: &'static str,
}

pub(crate) const SCRAPLING_TOOLS: [ScraplingTool; 17] = [
    ScraplingTool {
        name: "make_request",
        category: "One-Shot",
        description: "Send one HTTP request without opening a browser.",
        default_args: r#"{"url":"https://example.org"}"#,
    },
    ScraplingTool {
        name: "browser_fetch_once",
        category: "One-Shot",
        description: "Fetch one rendered page in a temporary browser session.",
        default_args: r#"{"url":"https://example.org"}"#,
    },
    ScraplingTool {
        name: "browser_open",
        category: "Sessions",
        description: "Open a reusable browser session for follow-up steps.",
        default_args: r#"{"url":"https://example.org"}"#,
    },
    ScraplingTool {
        name: "open_request_session",
        category: "Sessions",
        description: "Start a reusable HTTP session that keeps cookies.",
        default_args: r#"{"session_id":"http-1"}"#,
    },
    ScraplingTool {
        name: "close_session",
        category: "Sessions",
        description: "Close an active HTTP or browser session.",
        default_args: r#"{"session_id":""}"#,
    },
    ScraplingTool {
        name: "list_sessions",
        category: "Sessions",
        description: "List every open Scrapling session and its state.",
        default_args: "{}",
    },
    ScraplingTool {
        name: "browser_save_state",
        category: "Browser State",
        description: "Save cookies and storage from a browser session.",
        default_args: r#"{"session_id":"","path":""}"#,
    },
    ScraplingTool {
        name: "browser_load_state",
        category: "Browser State",
        description: "Restore saved cookies and storage into a session.",
        default_args: r#"{"session_id":"","path":""}"#,
    },
    ScraplingTool {
        name: "browser_fetch",
        category: "Interaction & Extraction",
        description: "Navigate an open browser session to a page URL.",
        default_args: r#"{"session_id":"","url":"https://example.org"}"#,
    },
    ScraplingTool {
        name: "session_make_request",
        category: "Interaction & Extraction",
        description: "Send an HTTP request inside an existing request session.",
        default_args: r#"{"session_id":"","url":"https://example.org"}"#,
    },
    ScraplingTool {
        name: "browser_screenshot",
        category: "Interaction & Extraction",
        description: "Capture a screenshot of the active browser page.",
        default_args: r#"{"session_id":""}"#,
    },
    ScraplingTool {
        name: "browser_observe",
        category: "Interaction & Extraction",
        description: "Read page structure, interactive controls, and text.",
        default_args: r#"{"session_id":""}"#,
    },
    ScraplingTool {
        name: "browser_extract",
        category: "Interaction & Extraction",
        description: "Extract elements matching CSS selectors from the page.",
        default_args: r#"{"session_id":"","selector":"a"}"#,
    },
    ScraplingTool {
        name: "browser_actions",
        category: "Interaction & Extraction",
        description: "Run click, input, or scroll actions on the active page.",
        default_args: r#"{"session_id":"","actions":[]}"#,
    },
    ScraplingTool {
        name: "browser_evaluate",
        category: "Interaction & Extraction",
        description: "Evaluate a JavaScript expression in the active page.",
        default_args: r#"{"session_id":"","expression":"document.title"}"#,
    },
    ScraplingTool {
        name: "browser_network_requests",
        category: "Network Inspection",
        description: "List captured network requests for a browser session.",
        default_args: r#"{"session_id":""}"#,
    },
    ScraplingTool {
        name: "browser_network_request",
        category: "Network Inspection",
        description: "Inspect headers and body details for one request.",
        default_args: r#"{"session_id":"","request_id":""}"#,
    },
];

const CATEGORIES: [&str; 5] = [
    "One-Shot",
    "Sessions",
    "Browser State",
    "Interaction & Extraction",
    "Network Inspection",
];

pub(crate) fn tool_by_name(name: &str) -> Option<&'static ScraplingTool> {
    SCRAPLING_TOOLS.iter().find(|t| t.name == name)
}

pub(super) fn tools_panel(a: &App, runtime_active: bool) -> String {
    let selected = tool_by_name(&a.scrapling_tool_selected).unwrap_or(&SCRAPLING_TOOLS[0]);
    let (status_label, status_cls) = if !a.live() {
        ("Offline", "off")
    } else if runtime_active {
        ("Ready", "on")
    } else {
        ("Runtime missing", "off")
    };
    let mut out = format!(
        r#"<div class="ps-scrapling-tools" aria-label="All 17 Scrapling Tools"><div class="ps-scrapling-head"><h4>All 17 Scrapling Tools</h4><span class="ps-cap-chip {status_cls}">{status_label}</span></div><p class="ps-set-note">Choose a tool to inspect or run it via <code>/api/scrapling/tools/{{name}}</code>. Runtime calls stay isolated from your saved browser profiles.</p>"#
    );
    for cat in CATEGORIES {
        let _ = write!(
            out,
            r#"<div class="ps-scrapling-group" role="group" aria-label="{cat}"><h5>{cat}</h5><div class="ps-scrapling-grid">"#
        );
        for tool in SCRAPLING_TOOLS.iter().filter(|t| t.category == cat) {
            let is_sel = tool.name == selected.name;
            let _ = write!(
                out,
                r#"<button type="button" class="ps-scrapling-tool{}" data-action="scrapling-tool-select" data-id="{}" aria-pressed="{is_sel}"><code>{}</code><span>{}</span></button>"#,
                if is_sel { " active" } else { "" },
                tool.name,
                tool.name,
                escape(tool.description)
            );
        }
        out.push_str("</div></div>");
    }
    let run_disabled = !a.live() || a.busy || a.scrapling_tool_busy;
    let _ = write!(
        out,
        r#"<div class="ps-scrapling-runner"><div class="ps-field"><label class="ps-flabel" for="scrapling-tool-args">Arguments (JSON) for <code>{}</code></label><textarea id="scrapling-tool-args" class="ps-in mono" rows="4" data-scope="parity" data-field="scrapling_tool_args" placeholder="{}" spellcheck="false">{}</textarea></div><div class="ps-scrapling-runbar">{}<span>{}</span></div>"#,
        selected.name,
        escape(selected.default_args),
        escape(&a.scrapling_tool_args),
        button(
            "scrapling-tool-run",
            selected.name,
            if a.scrapling_tool_busy {
                "Running…"
            } else {
                "Run tool"
            },
            "ps-btn primary sm",
            run_disabled
        ),
        if !a.live() {
            "Start the engine (Numera-Browser-cli serve) to run tools."
        } else if !runtime_active {
            "Install or repair the Scrapling runtime above before running tools."
        } else {
            selected.description
        }
    );
    match &a.scrapling_tool_output {
        Ok(value) if !value.is_null() => {
            let _ = write!(
                out,
                r#"<pre class="ps-code" role="status">{}</pre>"#,
                escape(&serde_json::to_string_pretty(value).unwrap_or_default())
            );
        }
        Err(message) => {
            let _ = write!(
                out,
                r#"<p role="alert" class="ps-hint">{}</p>"#,
                escape(message)
            );
        }
        _ => {}
    }
    out.push_str("</div></div>");
    out
}
