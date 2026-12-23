use super::*;

pub(super) fn trash_view(a: &App) -> String {
    let mut o = String::new();
    if !a.trash_error.is_empty() {
        let _ = write!(
            o,
            r#"<div class="ps-alert-banner" role="alert"><span aria-hidden="true">×</span><span>{}</span></div>"#,
            escape(&a.trash_error)
        );
    }
    let _ = write!(
        o,
        r#"<div class="ps-trash-bar"><span>Deleted profiles stay in Trash until you restore them or remove them permanently.</span><div class="ps-trash-actions">{}{}</div></div><div class="ps-scroll">"#,
        button("refresh-trash", "", "Refresh", "ps-btn ghost sm", a.busy),
        button(
            "empty-trash",
            "",
            "Empty trash",
            "ps-btn danger sm",
            a.busy || a.trash.is_empty()
        )
    );
    if a.trash_loading {
        o.push_str(r#"<div class="ps-empty"><p role="status">Loading trash…</p></div></div>"#);
        return o;
    }
    if a.trash.is_empty() {
        o.push_str(
            r#"<div class="ps-empty"><p>Trash is empty.</p><p>Profiles you delete move here first so you can restore them later.</p></div></div>"#,
        );
        return o;
    }
    o.push_str(r#"<table class="ps-table"><thead><tr><th scope="col">Profile</th><th scope="col">Deleted</th><th scope="col">Saved secrets</th><th scope="col">Actions</th></tr></thead><tbody>"#);
    for entry in &a.trash {
        let id = if !s(entry, "profile_id").is_empty() {
            s(entry, "profile_id")
        } else {
            s(entry, "id")
        };
        let name = {
            let n = text(&entry["name"]);
            if n.is_empty() { id.to_owned() } else { n }
        };
        let deleted_at = s(entry, "deleted_at");
        let has_secret = entry["has_vault_secret"] == true;
        let _ = write!(
            o,
            r#"<tr><td><div class="ps-name"><span class="ps-mono dim">{}</span><strong>{}</strong></div></td><td class="ps-mono dim">{}</td><td><span class="ps-trash-badge">{}</span></td><td><div class="ps-trash-actions"><button type="button" class="ps-btn ghost sm" data-action="restore-profile" data-id="{}" aria-label="Restore {}" {}>Restore</button><button type="button" class="ps-btn danger sm" data-action="purge-profile" data-id="{}" aria-label="Delete {} permanently" {}>Delete permanently</button></div></td></tr>"#,
            escape(id),
            escape(&name),
            if deleted_at.is_empty() {
                "—".into()
            } else {
                escape(deleted_at)
            },
            if has_secret {
                "Vault secret preserved"
            } else {
                "None"
            },
            escape(id),
            escape(&name),
            if a.busy { "disabled" } else { "" },
            escape(id),
            escape(&name),
            if a.busy { "disabled" } else { "" }
        );
    }
    o.push_str("</tbody></table></div>");
    o
}
