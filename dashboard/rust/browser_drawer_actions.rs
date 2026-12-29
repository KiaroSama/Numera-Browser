//! Live-saving action handlers for the Quick Profile Settings Side Drawer.
use super::*;

async fn save_drawer_profile(a: &App, mut profile: Value, message: &str) -> Result<(), ApiError> {
    let pid = s(&profile, "id").to_owned();
    if pid.is_empty() {
        return Ok(());
    }
    if a.live() {
        let _ = profile.as_object_mut().map(|o| o.remove("_rev"));
        let _ = request("PUT", &format!("/api/profiles/{pid}"), Some(profile)).await?;
        refresh().await?;
    } else {
        change(|app| {
            if let Some(slot) = app.profiles.iter_mut().find(|p| s(p, "id") == pid) {
                *slot = profile.clone();
            }
        });
    }
    let msg = message.to_owned();
    change(|app| {
        if let Some(obj) = app.form.as_object_mut() {
            obj.remove("drawerEdit");
        }
        app.say(&msg, false);
    });
    Ok(())
}

pub(super) async fn dispatch(act: &str, id: &str, a: &App) -> Result<bool, ApiError> {
    let pid = a.drawer_profile.clone();
    let Some(mut profile) = a.profiles.iter().find(|p| s(p, "id") == pid).cloned() else {
        if act.starts_with("drawer-") {
            return Ok(true);
        }
        return Ok(false);
    };
    match act {
        "drawer-edit" => {
            let key = id.to_owned();
            change(|app| {
                app.form["drawerEdit"] = json!(key);
            });
        }
        "drawer-cancel-edit" => {
            change(|app| {
                if let Some(obj) = app.form.as_object_mut() {
                    obj.remove("drawerEdit");
                }
            });
        }
        "drawer-toggle-ip" => {
            let signal = id.to_owned();
            let mut ip = strings(&profile["ipBased"]);
            if let Some(pos) = ip.iter().position(|k| k == &signal) {
                ip.remove(pos);
            } else {
                ip.push(signal.clone());
            }
            profile["ipBased"] = json!(ip);
            save_drawer_profile(a, profile, &format!("Updated {signal} IP mode.")).await?;
        }
        "drawer-toggle-clear" => {
            let key = id.to_owned();
            let mut list = strings(&profile["clearOnStart"]);
            if let Some(pos) = list.iter().position(|k| k == &key) {
                list.remove(pos);
            } else {
                list.push(key);
            }
            profile["clearOnStart"] = json!(list);
            save_drawer_profile(a, profile, "Storage setting updated.").await?;
        }
        "drawer-toggle-dnt" => {
            profile["dnt"] = json!(profile["dnt"] != true);
            save_drawer_profile(a, profile, "Do Not Track updated.").await?;
        }
        "drawer-clear-proxy" => {
            profile["proxy"] = Value::Null;
            save_drawer_profile(a, profile, "Proxy removed.").await?;
        }
        "drawer-set-geo" => {
            profile["geo"] = json!(id);
            save_drawer_profile(a, profile, "Geolocation updated.").await?;
        }
        "drawer-pick-hw" => {
            if let Some((field, value)) = id.split_once('|') {
                profile[field] = json!(value);
                save_drawer_profile(a, profile, "Hardware setting updated.").await?;
            }
        }
        "drawer-save-name" => {
            let next = s(&a.form, "drawerName").trim().to_owned();
            if !next.is_empty() {
                profile["name"] = json!(next);
                save_drawer_profile(a, profile, "Profile renamed.").await?;
            }
        }
        "drawer-save-note" => {
            profile["notes"] = json!(s(&a.form, "drawerNote").trim());
            save_drawer_profile(a, profile, "Note saved.").await?;
        }
        "drawer-save-folder" => {
            profile["folder"] = json!(s(&a.form, "drawerFolder").trim());
            save_drawer_profile(a, profile, "Folder updated.").await?;
        }
        "drawer-save-screen" => {
            profile["screen"] = json!(s(&a.form, "drawerScreen").trim());
            save_drawer_profile(a, profile, "Resolution updated.").await?;
        }
        "drawer-save-timezone" => {
            let tz = s(&a.form, "drawerTimezone").trim().to_owned();
            if !tz.is_empty() {
                let mut ip = strings(&profile["ipBased"]);
                ip.retain(|k| k != "timezone");
                profile["ipBased"] = json!(ip);
                profile["timezone"] = json!(tz);
                save_drawer_profile(a, profile, "Timezone updated.").await?;
            }
        }
        "drawer-save-launch-args" => {
            profile["launchArgs"] = json!(s(&a.form, "drawerLaunchArgs"));
            save_drawer_profile(a, profile, "Launch arguments saved.").await?;
        }
        "drawer-save-bookmarks" => {
            profile["bookmarks"] = json!(s(&a.form, "drawerBookmarks"));
            save_drawer_profile(a, profile, "Bookmarks saved.").await?;
        }
        "drawer-regen-fingerprint" => {
            regenerate_fingerprint(&mut profile);
            save_drawer_profile(a, profile, "Refreshed fingerprint.").await?;
        }
        _ => return Ok(false),
    }
    Ok(true)
}
