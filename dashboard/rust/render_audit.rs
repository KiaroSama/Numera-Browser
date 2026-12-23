use super::*;

pub(super) fn audit_badge(report: &Value, id: &str, name: &str) -> String {
    let score = number(report, "score");
    let raw_grade = s(report, "grade");
    let (grade, label, symbol) = match raw_grade {
        "good" => ("good", "Good", "✓"),
        "warn" => ("warn", "Warn", "!"),
        "risk" => ("risk", "Risk", "×"),
        _ if score >= 85 => ("good", "Good", "✓"),
        _ if score >= 60 => ("warn", "Warn", "!"),
        _ => ("risk", "Risk", "×"),
    };
    format!(
        r#"<button type="button" class="ps-audit-pill {grade}" data-action="audit-profile" data-id="{}" aria-label="Audit fingerprint for {}: score {score}, {label}" title="Inspect fingerprint consistency audit"><span aria-hidden="true">{symbol}</span><span class="ps-audit-num">{score}</span><span>{label}</span></button>"#,
        escape(id),
        escape(name)
    )
}

pub(super) fn audit_drawer(a: &App) -> String {
    let target = a.audit_target.as_str();
    let profile = a.profiles.iter().find(|p| s(p, "id") == target);
    let report = match (a.audits.get(target), profile) {
        (Some(r), _) if r["score"].is_number() => r.clone(),
        (_, Some(p)) => local_audit(p),
        _ => return String::new(),
    };
    let name = profile
        .map(|p| text(&p["name"]))
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| target.to_owned());
    let score = number(&report, "score");
    let grade = match s(&report, "grade") {
        "good" => ("good", "Good", "✓"),
        "warn" => ("warn", "Warn", "!"),
        "risk" => ("risk", "Risk", "×"),
        _ if score >= 85 => ("good", "Good", "✓"),
        _ if score >= 60 => ("warn", "Warn", "!"),
        _ => ("risk", "Risk", "×"),
    };
    let checked_at = s(&report, "checked_at");
    let findings = list(&report["findings"]);
    let mut o = format!(
        r#"<div class="ps-overlay" data-action="close-audit"><div class="ps-audit-drawer" role="dialog" aria-modal="true" aria-labelledby="ps-audit-title" data-action="noop"><div class="ps-drawer-h"><div><div class="ps-eyebrow">Fingerprint Audit</div><h2 class="ps-drawer-title" id="ps-audit-title">{}</h2></div><button type="button" id="close-audit" class="ps-x" data-action="close-audit" aria-label="Close audit drawer">{}</button></div><div class="ps-audit-summary"><div class="ps-audit-score {}">{score}</div><div class="ps-audit-meta"><span class="ps-audit-pill {}"><span aria-hidden="true">{}</span><span>{}</span></span><small>Profile ID: <code>{}</code>{}</small><small>Read-only check. Never changes profile data or launches a browser.</small></div></div><div class="ps-audit-findings">"#,
        escape(&name),
        icon("x"),
        grade.0,
        grade.0,
        grade.2,
        grade.1,
        escape(target),
        if checked_at.is_empty() {
            String::new()
        } else {
            format!(" · Checked {}", escape(checked_at))
        }
    );
    if findings.is_empty() {
        o.push_str(
            r#"<div class="ps-empty"><p>No consistency issues found. Every checked signal aligns.</p></div>"#,
        );
    } else {
        for f in findings {
            let sev = match s(&f, "severity") {
                "error" => ("error", "Error", "×"),
                "warn" => ("warn", "Warning", "!"),
                _ => ("info", "Info", "i"),
            };
            let field = s(&f, "field");
            let msg = s(&f, "message");
            let fix = s(&f, "suggestion");
            let _ = write!(
                o,
                r#"<article class="ps-finding {}"><div class="ps-finding-head"><span class="ps-finding-sev"><span aria-hidden="true">{}</span> {}</span><code>{}</code></div><p>{}</p>{}</article>"#,
                sev.0,
                sev.2,
                sev.1,
                escape(field),
                escape(msg),
                if fix.is_empty() {
                    String::new()
                } else {
                    format!(
                        r#"<p class="ps-finding-fix">Suggestion: {}</p>"#,
                        escape(fix)
                    )
                }
            );
        }
    }
    let _ = write!(
        o,
        r#"</div><div class="ps-drawer-foot">{}{}</div></div></div>"#,
        button(
            "audit-profile",
            target,
            "Re-run audit",
            "ps-btn ghost",
            a.busy
        ),
        button("close-audit", "", "Close", "ps-btn primary", false)
    );
    o
}
