//! CLI command definitions, execution, and human output for v0.50.0 features.
use crate::{
    catalog,
    cli::{
        application::Application,
        output::{Output, Tone},
        profile_commands::Outcome,
    },
    domain::{fingerprint_audit, search},
    http::v050_routes::{
        extract_proxy_country, load_proxies_safe, project_profiles_safe, resolve_install_root,
    },
    ownership::claims,
    storage::{
        cache_cleaner, dashboard::DashboardStore, locks::DataLock, paths::safe_id, repo::RepoError,
        trash,
    },
};
use clap::{Arg, ArgAction, Command};
use serde_json::{Map, Value, json};
use std::{collections::BTreeSet, fs, io, io::Write, time::Duration};

// Kept self-contained so historical cli/mod.rs negative-control swaps remain isolated.
fn base_command(name: &'static str, help: &'static str) -> Command {
    Command::new(name)
        .about(help)
        .args_override_self(true)
        .infer_long_args(true)
        .disable_help_subcommand(true)
}
fn agent_args(command: Command) -> Command {
    command
        .arg(
            Arg::new("json")
                .long("json")
                .action(ArgAction::SetTrue)
                .help("Print the result as JSON on stdout (and nothing else)"),
        )
        .arg(
            Arg::new("detach")
                .long("detach")
                .action(ArgAction::SetTrue)
                .help("Run in the background and print a job handle instead of blocking"),
        )
}
fn leaf(name: &'static str, help: &'static str) -> Command {
    agent_args(base_command(name, help))
}
fn group(name: &'static str, help: &'static str, commands: Vec<Command>) -> Command {
    agent_args(base_command(name, help))
        .subcommand_required(true)
        .subcommands(commands)
}
fn positional(name: &'static str, help: &'static str) -> Arg {
    Arg::new(name).required(true).help(help)
}
fn flag(name: &'static str, long: &'static str, help: &'static str) -> Arg {
    Arg::new(name)
        .long(long)
        .help(help)
        .action(ArgAction::SetTrue)
}

pub(crate) fn commands() -> Vec<Command> {
    vec![
        leaf(
            "audit-fingerprint",
            "Run a read-only fingerprint consistency audit for a profile",
        )
        .arg(positional("id", "Profile name or id")),
        group(
            "trash",
            "Manage soft-deleted profiles in local Trash",
            vec![
                leaf("list", "List profiles currently in Trash"),
                leaf("restore", "Restore a trashed profile to active storage")
                    .arg(positional("id", "Profile id in Trash")),
                leaf("purge", "Permanently delete a single trashed profile")
                    .arg(positional("id", "Profile id in Trash")),
                leaf("empty", "Permanently delete all profiles in Trash"),
            ],
        ),
        leaf(
            "search",
            "Search safe workspace fields (profiles, proxies, actions)",
        )
        .arg(positional("query", "Search text")),
        group(
            "cache",
            "Inspect or clean stale disposable caches and staging files",
            vec![
                leaf("status", "Show reclaimable cache size and breakdown"),
                leaf("clean", "Remove stale disposable caches and staging files"),
            ],
        ),
        leaf(
            "catalog",
            "Inspect embedded offline browser fingerprint and profile catalogs",
        )
        .arg(Arg::new("section").required(false).help(
            "Optional catalog section (e.g. webgl, timezones, languages, fonts, countries, all)",
        )),
    ]
}

fn load_profile_for_audit(
    service: &Application<'_>,
    reference: &str,
    time: f64,
) -> Result<Option<Value>, RepoError> {
    let resolved_id = match service.repo.resolve(reference, time)? {
        Some(profile) => profile.id,
        None if safe_id(reference).is_ok() => reference.to_owned(),
        None => return Ok(None),
    };
    let dashboard = DashboardStore::new(
        service.root.to_path_buf(),
        service.password.map(str::to_owned),
    );
    if let Some(record) = dashboard.get(&resolved_id)?
        && record.is_object()
    {
        return Ok(Some(record));
    }
    let raw_path = service.repo.path(&resolved_id, "profiles")?;
    let bytes = match fs::read(raw_path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err.into()),
    };
    let value: Value =
        serde_json::from_slice(&bytes).map_err(|err| RepoError::InvalidRecord(err.to_string()))?;
    Ok(value.is_object().then_some(value))
}

fn text<'a>(args: &'a Map<String, Value>, key: &str) -> Option<&'a str> {
    args.get(key).and_then(Value::as_str)
}

fn required<'a>(args: &'a Map<String, Value>, key: &str) -> Result<&'a str, RepoError> {
    text(args, key)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| RepoError::Message(format!("Native command requires {key}")))
}

pub(crate) fn run(
    service: &Application<'_>,
    args: &Map<String, Value>,
    time: f64,
) -> Result<Outcome, RepoError> {
    match required(args, "command")? {
        "audit-fingerprint" => {
            let reference = required(args, "id")?;
            let Some(profile) = load_profile_for_audit(service, reference, time)? else {
                return Ok(Outcome::failed(format!(
                    "No profile matching '{reference}'."
                )));
            };
            let proxy_country = extract_proxy_country(&profile);
            let report =
                fingerprint_audit::audit_profile_fingerprint(&profile, proxy_country.as_deref());
            Ok(Outcome::success(
                serde_json::to_value(report).map_err(io::Error::other)?,
            ))
        }
        "trash" => run_trash(service, args),
        "search" => {
            let query = text(args, "query").unwrap_or("");
            let dashboard = DashboardStore::new(
                service.root.to_path_buf(),
                service.password.map(str::to_owned),
            );
            let profiles = project_profiles_safe(dashboard.list().unwrap_or_default());
            let proxies = load_proxies_safe(service.root);
            let response = search::search_workspace(query, &profiles, &proxies);
            Ok(Outcome::success(
                serde_json::to_value(response).map_err(io::Error::other)?,
            ))
        }
        "cache" => {
            let install_root = resolve_install_root(service.root);
            match required(args, "cache_command")? {
                "status" => {
                    let inventory = cache_cleaner::inspect_caches(&install_root, service.root);
                    Ok(Outcome::success(
                        serde_json::to_value(inventory).map_err(io::Error::other)?,
                    ))
                }
                "clean" => {
                    let result = cache_cleaner::clean_caches(&install_root, service.root)?;
                    Ok(Outcome::success(
                        serde_json::to_value(result).map_err(io::Error::other)?,
                    ))
                }
                other => Err(RepoError::Message(format!(
                    "Unknown cache subcommand: {other}"
                ))),
            }
        }
        "catalog" => {
            let value = match text(args, "section").filter(|s| !s.is_empty()) {
                Some(name) => catalog::section(name),
                None => catalog::summary(),
            };
            match value {
                Ok(payload) => Ok(Outcome::success(payload)),
                Err(err) => Ok(Outcome::failed(err.to_string())),
            }
        }
        other => Err(RepoError::Message(format!(
            "Unknown v0.50 command: {other}"
        ))),
    }
}

fn run_trash(service: &Application<'_>, args: &Map<String, Value>) -> Result<Outcome, RepoError> {
    match required(args, "trash_command")? {
        "list" => match trash::list_trashed(service.root) {
            Ok(items) => Ok(Outcome::success(
                serde_json::to_value(items).map_err(io::Error::other)?,
            )),
            Err(err) => Ok(Outcome::failed(err.to_string())),
        },
        "restore" => {
            let id = required(args, "id")?;
            match trash::restore_from_trash(service.root, id) {
                Ok(meta) => Ok(Outcome::success(
                    serde_json::to_value(meta).map_err(io::Error::other)?,
                )),
                Err(err) => Ok(Outcome::failed(err.to_string())),
            }
        }
        "purge" => {
            let id = required(args, "id")?;
            match trash::purge_trashed(service.root, id) {
                Ok(deleted) => Ok(Outcome::success(json!({
                    "deleted": deleted,
                    "profile_id": id,
                }))),
                Err(err) => Ok(Outcome::failed(err.to_string())),
            }
        }
        "empty" => match trash::empty_trash(service.root) {
            Ok(removed) => Ok(Outcome::success(json!({ "removed": removed }))),
            Err(err) => Ok(Outcome::failed(err.to_string())),
        },
        other => Err(RepoError::Message(format!(
            "Unknown trash subcommand: {other}"
        ))),
    }
}

/// Move one or more profiles to Trash instead of permanently deleting them.
pub(crate) fn soft_delete_observed(
    service: &Application<'_>,
    references: &[String],
    yes: bool,
    time: f64,
    confirm: impl FnOnce(usize) -> Result<bool, RepoError>,
    mut event: impl FnMut(&str, Option<Tone>) -> Result<(), RepoError>,
) -> Result<Outcome, RepoError> {
    let mut targets = Vec::new();
    let mut seen = BTreeSet::new();
    let mut missing = Vec::new();
    for reference in references {
        match service.repo.resolve(reference, time) {
            Ok(Some(profile)) => {
                if seen.insert(profile.id.clone()) {
                    targets.push((reference.clone(), profile));
                }
            }
            Ok(None) => missing.push(reference.clone()),
            Err(error) => {
                event(&error.to_string(), Some(Tone::Red))?;
                return Ok(Outcome::failed(error.to_string()));
            }
        }
    }
    if !missing.is_empty() {
        let message = format!("No profile matching '{}'.", missing.join(", "));
        event(&message, Some(Tone::Red))?;
        return Ok(Outcome::failed(format!(
            "no profile matching '{}'",
            missing.join(", ")
        )));
    }
    if targets.is_empty() {
        let message = format!("No profile matching '{}'.", references.join(", "));
        event(&message, Some(Tone::Red))?;
        return Ok(Outcome::failed(format!(
            "no profile matching '{}'",
            references.join(", ")
        )));
    }
    if !yes && !confirm(targets.len())? {
        event("Aborted.", None)?;
        return Ok(Outcome::success(json!({"ok":false,"aborted":true})));
    }
    let mut removed = Vec::new();
    let mut failed = Vec::new();
    for (reference, profile) in targets {
        let name = crate::conversion::value_text(&profile.name);
        if let Err(err) = ensure_idle(service, &profile.id) {
            event(
                &format!("Could not move '{name}' to Trash: {err}"),
                Some(Tone::Red),
            )?;
            failed.push(json!({"id":profile.id,"name":profile.name,"error":short_error(&err)}));
            continue;
        }
        let lock = DataLock::transaction(service.root)?;
        let _guard = lock.acquire_configured()?;
        match trash::move_to_trash(service.root, &profile.id) {
            Ok(meta) => {
                event(&format!("Moved '{name}' to Trash."), Some(Tone::Green))?;
                removed.push(json!({
                    "id": profile.id,
                    "name": profile.name,
                    "trashed": true,
                    "deleted_at": meta.deleted_at,
                    "has_vault_secret": meta.has_vault_secret,
                }));
            }
            Err(trash::TrashError::NotFound(_)) => {
                event(&format!("'{name}' was already gone."), Some(Tone::Dim))?;
                missing.push(reference);
            }
            Err(err) => {
                let message = err.to_string();
                event(
                    &format!("Could not move '{name}' to Trash: {message}"),
                    Some(Tone::Red),
                )?;
                failed.push(json!({"id":profile.id,"name":profile.name,"error":message}));
            }
        }
    }
    if removed.len() == 1 && failed.is_empty() && missing.is_empty() {
        let mut result = removed
            .pop()
            .and_then(|v| v.as_object().cloned())
            .ok_or_else(|| RepoError::Message("Trashed profile result missing".into()))?;
        result.insert("ok".into(), true.into());
        return Ok(Outcome::success(Value::Object(result)));
    }
    let success = failed.is_empty() && missing.is_empty();
    Ok(Outcome {
        exit: i32::from(!success),
        payload: json!({"ok":success,"trashed":true,"removed":removed,"missing":missing,"failed":failed}),
    })
}

fn ensure_idle(service: &Application<'_>, id: &str) -> Result<(), RepoError> {
    if service.sessions.owns(id)? {
        service.sessions.stop(id, Duration::from_secs(10))?;
    }
    if service.sessions.running(id)? {
        claims::refuse_if_busy(service.root, id, service.host)
            .map_err(|err| RepoError::SessionBusy(err.to_string()))?;
    }
    Ok(())
}

fn short_error(error: &RepoError) -> String {
    error
        .to_string()
        .lines()
        .next()
        .unwrap_or("")
        .chars()
        .take(200)
        .collect()
}

pub(crate) fn permanent_flag() -> clap::Arg {
    flag(
        "permanent",
        "permanent",
        "Permanently delete instead of moving to Trash",
    )
}

pub(crate) fn trash_flag() -> clap::Arg {
    flag(
        "trash",
        "trash",
        "Move profile(s) to Trash instead of deleting permanently",
    )
}

pub(crate) fn wants_trash(args: &Map<String, Value>) -> bool {
    args.get("trash") == Some(&Value::Bool(true))
}

pub(crate) fn render(
    output: &mut Output<impl Write, impl Write>,
    args: &Map<String, Value>,
    payload: &Value,
) -> Result<bool, RepoError> {
    let command = text(args, "command").unwrap_or("");
    if payload.get("ok") == Some(&Value::Bool(false))
        && let Some(err) = payload.get("error").and_then(Value::as_str)
    {
        output.say(err, Some(Tone::Red))?;
        return Ok(true);
    }
    match command {
        "audit-fingerprint" => {
            let id = payload["profile_id"].as_str().unwrap_or("?");
            let score = payload["score"].as_u64().unwrap_or(0);
            let grade = payload["grade"].as_str().unwrap_or("?");
            let count = payload["findings"].as_array().map_or(0, Vec::len);
            output.say(
                &format!("Profile {id}: score {score}/100 ({grade}), {count} finding(s)"),
                None,
            )?;
            if let Some(findings) = payload["findings"].as_array() {
                for finding in findings {
                    let sev = finding["severity"].as_str().unwrap_or("info");
                    let code = finding["code"].as_str().unwrap_or("");
                    let msg = finding["message"].as_str().unwrap_or("");
                    output.say(&format!("  [{sev}] {code}: {msg}"), None)?;
                }
            }
            Ok(true)
        }
        "trash" => match text(args, "trash_command").unwrap_or("") {
            "list" => {
                let items = payload.as_array().map(Vec::as_slice).unwrap_or(&[]);
                if items.is_empty() {
                    output.say("Trash is empty.", Some(Tone::Dim))?;
                } else {
                    for item in items {
                        let id = item["profile_id"].as_str().unwrap_or("?");
                        let name = item["name"].as_str().unwrap_or(id);
                        let when = item["deleted_at"].as_str().unwrap_or("");
                        output.say(&format!("{id}  {name}  ({when})"), None)?;
                    }
                }
                Ok(true)
            }
            "restore" => {
                let id = payload["profile_id"].as_str().unwrap_or("?");
                output.say(&format!("Restored profile '{id}'."), Some(Tone::Green))?;
                Ok(true)
            }
            "purge" => {
                let id = payload["profile_id"].as_str().unwrap_or("?");
                let deleted = payload["deleted"].as_bool().unwrap_or(false);
                let msg = if deleted {
                    format!("Permanently deleted '{id}' from Trash.")
                } else {
                    format!("Profile '{id}' was not in Trash.")
                };
                output.say(&msg, None)?;
                Ok(true)
            }
            "empty" => {
                let removed = payload["removed"].as_u64().unwrap_or(0);
                output.say(&format!("Removed {removed} profile(s) from Trash."), None)?;
                Ok(true)
            }
            _ => Ok(false),
        },
        "search" => {
            let total = payload["total_hits"].as_u64().unwrap_or(0);
            output.say(&format!("{total} match(es)"), None)?;
            for (section, label_key) in [
                ("profiles", "name"),
                ("proxies", "label"),
                ("actions", "label"),
            ] {
                if let Some(items) = payload[section].as_array() {
                    for item in items {
                        let id = item["id"].as_str().unwrap_or("");
                        let label = item[label_key].as_str().unwrap_or(id);
                        output.say(&format!("  [{section}] {id}: {label}"), None)?;
                    }
                }
            }
            Ok(true)
        }
        "cache" => match text(args, "cache_command").unwrap_or("") {
            "status" => {
                let size = payload["formatted_size"].as_str().unwrap_or("0 B");
                output.say(&format!("Reclaimable caches: {size}"), None)?;
                if let Some(cats) = payload["categories"].as_array() {
                    for cat in cats {
                        let label = cat["label"].as_str().unwrap_or("");
                        let count = cat["item_count"].as_u64().unwrap_or(0);
                        let bytes = cat["bytes"].as_u64().unwrap_or(0);
                        output.say(
                            &format!(
                                "  {label}: {} ({count} item(s))",
                                cache_cleaner::format_bytes(bytes)
                            ),
                            None,
                        )?;
                    }
                }
                Ok(true)
            }
            "clean" => {
                let freed = payload["formatted_freed"].as_str().unwrap_or("0 B");
                let removed = payload["removed_items"].as_u64().unwrap_or(0);
                let skipped = payload["skipped_active"].as_u64().unwrap_or(0);
                output.say(
                    &format!(
                        "Cleaned {removed} item(s), freed {freed} (skipped {skipped} active)."
                    ),
                    Some(Tone::Green),
                )?;
                Ok(true)
            }
            _ => Ok(false),
        },
        "catalog" => {
            if let Some(counts) = payload.get("counts").and_then(Value::as_object) {
                output.say("Embedded catalog summary:", None)?;
                for (key, value) in counts {
                    output.say(&format!("  {key}: {value}"), None)?;
                }
            } else if let Some(count) = payload.get("count").and_then(Value::as_u64) {
                output.say(&format!("{count} item(s)"), None)?;
                if let Some(items) = payload.get("items").and_then(Value::as_array) {
                    for item in items.iter().take(25) {
                        let line = item
                            .as_str()
                            .map(str::to_owned)
                            .unwrap_or_else(|| item.to_string());
                        output.say(&format!("  {line}"), None)?;
                    }
                    if items.len() > 25 {
                        output.say(
                            &format!("  ... ({} more)", items.len() - 25),
                            Some(Tone::Dim),
                        )?;
                    }
                }
            } else if let (Some(vendors), Some(renderers)) = (
                payload.get("vendor_count").and_then(Value::as_u64),
                payload.get("renderer_count").and_then(Value::as_u64),
            ) {
                output.say(
                    &format!("WebGL catalog: {vendors} vendor(s), {renderers} renderer(s)"),
                    None,
                )?;
            } else {
                output.say(&payload.to_string(), None)?;
            }
            Ok(true)
        }
        _ => Ok(false),
    }
}
