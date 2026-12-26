use super::{profile_errors, profile_routes::Profiles, request_body::ObjectBody};
use crate::{
    conversion::truth,
    ownership::claims,
    storage::{locks::DataLock, repo::RepoError, trash},
};
use axum::{
    Json,
    extract::{Path, RawQuery, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::{Map, Value, json};
use std::{
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

fn parse_permanent_flag(raw: &str) -> Result<Option<bool>, &'static str> {
    if raw.is_empty() {
        return Ok(None);
    }
    let url = reqwest::Url::parse(&format!("http://localhost/?{raw}"))
        .map_err(|_| "invalid query string")?;
    let mut result = None;
    for (key, value) in url.query_pairs() {
        if key == "permanent" {
            result = Some(match value.as_ref() {
                "true" | "1" => true,
                "false" | "0" => false,
                _ => return Err("query parameter 'permanent' must be 'true' or 'false'"),
            });
        }
    }
    Ok(result)
}

fn exists(state: &Profiles, id: &str) -> Result<bool, RepoError> {
    Ok(state
        .dashboard
        .get(id)?
        .is_some_and(|record| truth(&record))
        || state.engine.get(id)?.is_some())
}
fn prepare_remove(state: &Profiles, id: &str) -> Result<bool, RepoError> {
    if !exists(state, id)? {
        return Ok(false);
    }
    if state.sessions.owns(id)? {
        state.sessions.stop(id, Duration::from_secs(10))?;
    }
    // Preserve the original busy refusal vocabulary; only actual owned trees
    // above may be stopped, and the storage lease remains the final race gate.
    if state.sessions.running(id)? {
        claims::refuse_if_busy(&state.root, id, &state.host)
            .map_err(|error| RepoError::SessionBusy(error.to_string()))?;
    }
    Ok(true)
}
fn remove(state: &Profiles, id: &str) -> Result<bool, RepoError> {
    if !prepare_remove(state, id)? {
        return Ok(false);
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(std::io::Error::other)?
        .as_secs_f64();
    state.dashboard.delete(id, &state.host, now)?;
    Ok(true)
}
fn trash_one(
    state: &Profiles,
    id: &str,
) -> Result<Result<trash::TrashedProfileMeta, trash::TrashError>, RepoError> {
    let lock = DataLock::transaction(&state.root)?;
    let _guard = lock.acquire_configured()?;
    Ok(trash::move_to_trash(&state.root, id))
}
fn soft_remove(state: &Profiles, id: &str) -> Result<Response, RepoError> {
    if !prepare_remove(state, id)? {
        return Ok(profile_errors::detail(
            StatusCode::NOT_FOUND,
            "profile not found",
        ));
    }
    match trash_one(state, id)? {
        Ok(meta) => Ok(Json(json!({
            "ok": true,
            "trashed": true,
            "profile_id": meta.profile_id,
            "name": meta.name,
            "deleted_at": meta.deleted_at,
            "has_vault_secret": meta.has_vault_secret
        }))
        .into_response()),
        Err(trash::TrashError::InvalidId(msg)) => {
            Ok(profile_errors::detail(StatusCode::BAD_REQUEST, msg))
        }
        Err(trash::TrashError::NotFound(msg)) => {
            Ok(profile_errors::detail(StatusCode::NOT_FOUND, msg))
        }
        Err(trash::TrashError::Conflict(msg)) => {
            Ok(profile_errors::detail(StatusCode::CONFLICT, msg))
        }
        Err(trash::TrashError::CorruptMeta(msg)) => Ok(profile_errors::detail(
            StatusCode::INTERNAL_SERVER_ERROR,
            msg,
        )),
        Err(trash::TrashError::Io(err)) => Err(RepoError::Io(err)),
    }
}
fn parse_bulk_flags(body: &Map<String, Value>) -> Result<(bool, bool), &'static str> {
    let permanent = match body.get("permanent") {
        None => None,
        Some(Value::Bool(val)) => Some(*val),
        Some(_) => return Err("'permanent' must be a boolean"),
    };
    let trash = match body.get("trash") {
        None => None,
        Some(Value::Bool(val)) => Some(*val),
        Some(_) => return Err("'trash' must be a boolean"),
    };
    match (permanent, trash) {
        (Some(p), Some(t)) if p == t => Err("'permanent' and 'trash' conflict"),
        (Some(p), _) => Ok((p, true)),
        (None, Some(t)) => Ok((!t, true)),
        // Preserve historical permanent-delete 3-key contract when neither flag is supplied.
        (None, None) => Ok((true, false)),
    }
}
fn truncate_error(message: impl std::fmt::Display) -> String {
    message
        .to_string()
        .lines()
        .next()
        .unwrap_or("")
        .chars()
        .take(200)
        .collect()
}
pub(super) async fn single(
    State(state): State<Arc<Profiles>>,
    Path(id): Path<String>,
    RawQuery(raw): RawQuery,
) -> Response {
    // Explicit `?permanent=false` (used by Dashboard UI) moves to Trash.
    // Omitted `permanent` keeps historical HTTP permanent-delete contract compatibility.
    let permanent = match parse_permanent_flag(raw.as_deref().unwrap_or_default()) {
        Ok(val) => val.unwrap_or(true),
        Err(msg) => return profile_errors::detail(StatusCode::BAD_REQUEST, msg),
    };
    match super::admission::blocking(move || {
        if permanent {
            match remove(&state, &id)? {
                true => Ok(Json(json!({"ok":true})).into_response()),
                false => Ok(profile_errors::detail(
                    StatusCode::NOT_FOUND,
                    "profile not found",
                )),
            }
        } else {
            soft_remove(&state, &id)
        }
    })
    .await
    {
        Ok(Ok(response)) => response,
        Ok(Err(error)) => profile_errors::storage(error),
        _ => (StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error").into_response(),
    }
}
fn remove_many(state: &Profiles, body: Map<String, Value>) -> Response {
    let Some(ids) = body
        .get("ids")
        .and_then(Value::as_array)
        .filter(|rows| rows.iter().all(Value::is_string))
    else {
        return profile_errors::detail(
            StatusCode::BAD_REQUEST,
            "'ids' must be a list of profile ids",
        );
    };
    let (permanent, explicit_flag) = match parse_bulk_flags(&body) {
        Ok(val) => val,
        Err(msg) => return profile_errors::detail(StatusCode::BAD_REQUEST, msg),
    };
    let mut removed = Vec::new();
    let mut missing = Vec::new();
    let mut failed = Vec::new();
    for id in ids.iter().filter_map(Value::as_str) {
        if permanent {
            match remove(state, id) {
                Ok(true) => removed.push(id),
                Ok(false) => missing.push(id),
                Err(error) => failed.push(json!({"id": id, "error": truncate_error(error)})),
            }
            continue;
        }
        match prepare_remove(state, id) {
            Ok(false) => missing.push(id),
            Ok(true) => match trash_one(state, id) {
                Ok(Ok(_)) => removed.push(id),
                Ok(Err(trash::TrashError::NotFound(_))) => missing.push(id),
                Ok(Err(error)) => failed.push(json!({"id": id, "error": truncate_error(error)})),
                Err(error) => failed.push(json!({"id": id, "error": truncate_error(error)})),
            },
            Err(error) => failed.push(json!({"id": id, "error": truncate_error(error)})),
        }
    }
    if explicit_flag {
        Json(json!({"removed":removed,"missing":missing,"failed":failed,"trashed":!permanent}))
            .into_response()
    } else {
        Json(json!({"removed":removed,"missing":missing,"failed":failed})).into_response()
    }
}
pub(super) async fn bulk(
    State(state): State<Arc<Profiles>>,
    ObjectBody(body): ObjectBody,
) -> Response {
    match super::admission::blocking(move || remove_many(&state, body)).await {
        Ok(response) => response,
        _ => (StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error").into_response(),
    }
}
