use super::*;
use ferrav::{Avatar, ColorOptions};

#[path = "render_drawer_gologin.rs"]
mod gologin;

/// GoLogin-style right-hand Quick Profile Settings side drawer.
pub fn quick_drawer(a: &App) -> String {
    let Some(p) = a.profiles.iter().find(|p| s(p, "id") == a.drawer_profile) else {
        return String::new();
    };
    let id = s(p, "id");
    let name = s(p, "name");
    let running = s(p, "status") == "running";
    let issues = coherence(p);
    let score = 100usize.saturating_sub(issues.len() * 22);
    let avatar = Avatar::builder()
        .text(if id.is_empty() { "?" } else { id })
        .size(36)
        .padding(0.06)
        .colors(ColorOptions {
            hues: Vec::new(),
            saturation: 0.46,
            grayscale_saturation: 0.12,
            lightness: (0.44, 0.74),
            grayscale_lightness: (0.32, 0.62),
        })
        .build()
        .map(|av| av.to_svg())
        .unwrap_or_default();
    let proxy_label = if p["proxy"].is_object() {
        format!(
            "{}://{}:{}",
            s(&p["proxy"], "type").to_lowercase(),
            s(&p["proxy"], "host"),
            text(&p["proxy"]["port"])
        )
    } else {
        "Without proxy".into()
    };
    let mut o = String::with_capacity(2048);
    let _ = write!(
        o,
        r#"<div class="gl-drawer-scrim" data-action="close-drawer" aria-hidden="true"></div><aside class="ps-drawer gl-quick-drawer" role="dialog" aria-modal="false" aria-label="Quick profile settings"><header class="gl-drawer-head"><span class="ps-identicon" style="width:36px;height:36px" aria-hidden="true">{avatar}</span><div class="gl-drawer-title-wrap"><h2 class="gl-drawer-title">{}</h2><span class="gl-drawer-sub">{} · {} · {score}%</span></div>{}</header><div class="ps-drawer-body gl-drawer-body">"#,
        escape(name),
        escape(s(p, "folder")),
        if running { "Running" } else { "Ready" },
        button("close-drawer", "", &icon_at("x", 15), "ps-x", false)
    );
    let _ = write!(
        o,
        r#"<div class="gl-drawer-actions">{}{}{}</div>"#,
        button(
            "run",
            id,
            &format!(
                "{} {}",
                icon_at(if running { "stop" } else { "run" }, 13),
                if running { "Stop" } else { "Run" }
            ),
            if running {
                "ps-btn danger sm"
            } else {
                "ps-btn primary sm"
            },
            a.busy
        ),
        button("edit", id, "Open full editor", "ps-btn ghost sm", a.busy),
        button("audit-profile", id, "Audit", "ps-btn ghost sm", a.busy),
    );
    o.push_str(&gologin::body_sections(a, p, id, &proxy_label));
    if !issues.is_empty() {
        let _ = write!(
            o,
            r#"<div class="gl-drawer-card gl-warn-card"><div class="gl-drawer-card-h"><span>Coherence warnings</span></div><ul class="gl-issue-list">"#
        );
        for issue in issues {
            let _ = write!(o, "<li>{}</li>", escape(&issue));
        }
        o.push_str("</ul></div>");
    }
    o.push_str(r#"</div><footer class="gl-drawer-foot">"#);
    if a.live() {
        o.push_str(&button(
            "profile-ip-check",
            id,
            "Check IP",
            "ps-btn ghost sm",
            a.busy,
        ));
    }
    o.push_str(&button("clone", id, "Clone", "ps-btn ghost sm", a.busy));
    o.push_str(&button(
        "delete-profile",
        id,
        "Delete",
        "ps-btn danger sm",
        a.busy,
    ));
    o.push_str("</footer></aside>");
    o
}
