//! HTTP routes for v0.50.0 capabilities: fingerprint audit, trash, search, and cache cleaner.
use super::{profile_errors, profile_routes::Profiles};
use crate::{
    catalog::{self, CatalogError},
    domain::{fingerprint_audit, search},
    storage::{cache_cleaner, paths::safe_id, repo::RepoError, trash},
};
use axum::{
    Json, Router,
    extract::{Path, RawQuery, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{delete, get, post},
};
use serde_json::{Value, json};
use std::{
    fs, io,
    path::{Path as FsPath, PathBuf},
    sync::Arc,
};

pub(super) fn routes(state: Arc<Profiles>) -> Router {
    Router::new()
        .route("/api/catalog", get(catalog_summary))
        .route("/api/catalog/{section}", get(catalog_section))
        .route("/api/profiles/trash", get(trash_list))
        .route("/api/profiles/trash/empty", post(trash_empty))
        .route("/api/profiles/trash/{pid}", delete(trash_purge))
        .route("/api/profiles/{pid}/audit", post(audit_profile))
        .route("/api/profiles/{pid}/restore", post(trash_restore))
        .route("/api/search", get(workspace_search))
        .route("/api/storage/caches", get(cache_status))
        .route("/api/storage/caches/clean", post(cache_clean))
        .with_state(state)
}

fn parse_search_query(raw: &str) -> String {
    reqwest::Url::parse(&format!("http://localhost/?{raw}"))
        .ok()
        .and_then(|url| {
            url.query_pairs()
                .find(|(key, _)| key == "q")
                .map(|(_, value)| value.into_owned())
        })
        .unwrap_or_default()
}

fn trash_error(err: trash::TrashError) -> Response {
    match err {
        trash::TrashError::InvalidId(msg) => profile_errors::detail(StatusCode::BAD_REQUEST, msg),
        trash::TrashError::NotFound(msg) => profile_errors::detail(StatusCode::NOT_FOUND, msg),
        trash::TrashError::Conflict(msg) => profile_errors::detail(StatusCode::CONFLICT, msg),
        trash::TrashError::CorruptMeta(msg) => {
            profile_errors::detail(StatusCode::INTERNAL_SERVER_ERROR, msg)
        }
        trash::TrashError::Io(_) => {
            (StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error").into_response()
        }
    }
}

pub(super) fn load_profile_record(state: &Profiles, id: &str) -> Result<Option<Value>, RepoError> {
    if safe_id(id).is_err() {
        return Ok(None);
    }
    if let Some(record) = state.dashboard.get(id)?
        && record.is_object()
    {
        return Ok(Some(record));
    }
    let raw_path = state.engine.path(id, "profiles")?;
    let bytes = match fs::read(raw_path) {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err.into()),
    };
    let parsed: Value =
        serde_json::from_slice(&bytes).map_err(|err| RepoError::InvalidRecord(err.to_string()))?;
    Ok(parsed.is_object().then_some(parsed))
}

pub(crate) fn extract_proxy_country(profile: &Value) -> Option<String> {
    profile
        .get("proxy_country")
        .and_then(Value::as_str)
        .or_else(|| profile.get("proxyCountry").and_then(Value::as_str))
        .or_else(|| profile.get("country").and_then(Value::as_str))
        .or_else(|| {
            profile
                .get("proxy")
                .and_then(|p| p.get("country"))
                .and_then(Value::as_str)
        })
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

/// Read only non-secret proxy fields directly so search works even when the vault is locked.
pub(crate) fn load_proxies_safe(root: &FsPath) -> Vec<Value> {
    let Ok(bytes) = fs::read(root.join("proxies.json")) else {
        return Vec::new();
    };
    let Ok(Value::Array(rows)) = serde_json::from_slice::<Value>(&bytes) else {
        return Vec::new();
    };
    rows.into_iter()
        .filter_map(|row| {
            let obj = row.as_object()?;
            let mut safe = serde_json::Map::new();
            for key in ["id", "label", "host", "country", "status"] {
                if let Some(val) = obj.get(key)
                    && val.is_string()
                {
                    safe.insert(key.to_owned(), val.clone());
                }
            }
            Some(Value::Object(safe))
        })
        .collect()
}

/// Project only safe, non-secret profile fields for workspace search.
pub(crate) fn project_profiles_safe(profiles: Vec<Value>) -> Vec<Value> {
    profiles
        .into_iter()
        .filter_map(|item| {
            let obj = item.as_object()?;
            let mut safe = serde_json::Map::new();
            for key in ["id", "name", "folder", "engine", "status"] {
                if let Some(val) = obj.get(key)
                    && val.is_string()
                {
                    safe.insert(key.to_owned(), val.clone());
                }
            }
            if let Some(Value::Array(tags)) = obj.get("tags") {
                let clean: Vec<Value> = tags.iter().filter(|t| t.is_string()).cloned().collect();
                safe.insert("tags".to_owned(), Value::Array(clean));
            }
            Some(Value::Object(safe))
        })
        .collect()
}

pub(crate) fn resolve_install_root(data_root: &FsPath) -> PathBuf {
    std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(FsPath::to_path_buf))
        .or_else(|| data_root.parent().map(FsPath::to_path_buf))
        .unwrap_or_else(|| data_root.to_path_buf())
}

async fn audit_profile(State(state): State<Arc<Profiles>>, Path(pid): Path<String>) -> Response {
    match super::admission::blocking(move || -> Result<Option<Value>, RepoError> {
        let Some(profile) = load_profile_record(&state, &pid)? else {
            return Ok(None);
        };
        let proxy_country = extract_proxy_country(&profile);
        let report =
            fingerprint_audit::audit_profile_fingerprint(&profile, proxy_country.as_deref());
        let value = serde_json::to_value(report).map_err(io::Error::other)?;
        Ok(Some(value))
    })
    .await
    {
        Ok(Ok(Some(report))) => Json(report).into_response(),
        Ok(Ok(None)) => profile_errors::detail(StatusCode::NOT_FOUND, "profile not found"),
        Ok(Err(error)) => profile_errors::storage(error),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error").into_response(),
    }
}

async fn trash_list(State(state): State<Arc<Profiles>>) -> Response {
    match super::admission::blocking(move || trash::list_trashed(&state.root)).await {
        Ok(Ok(items)) => Json(items).into_response(),
        Ok(Err(error)) => trash_error(error),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error").into_response(),
    }
}

async fn trash_restore(State(state): State<Arc<Profiles>>, Path(pid): Path<String>) -> Response {
    match super::admission::blocking(move || trash::restore_from_trash(&state.root, &pid)).await {
        Ok(Ok(meta)) => Json(meta).into_response(),
        Ok(Err(error)) => trash_error(error),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error").into_response(),
    }
}

async fn trash_purge(State(state): State<Arc<Profiles>>, Path(pid): Path<String>) -> Response {
    match super::admission::blocking(move || {
        trash::purge_trashed(&state.root, &pid).map(|deleted| (deleted, pid))
    })
    .await
    {
        Ok(Ok((deleted, profile_id))) => {
            Json(json!({ "deleted": deleted, "profile_id": profile_id })).into_response()
        }
        Ok(Err(error)) => trash_error(error),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error").into_response(),
    }
}

async fn trash_empty(State(state): State<Arc<Profiles>>) -> Response {
    match super::admission::blocking(move || trash::empty_trash(&state.root)).await {
        Ok(Ok(removed)) => Json(json!({ "removed": removed })).into_response(),
        Ok(Err(error)) => trash_error(error),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error").into_response(),
    }
}

async fn workspace_search(State(state): State<Arc<Profiles>>, RawQuery(raw): RawQuery) -> Response {
    let q = parse_search_query(raw.as_deref().unwrap_or_default());
    match super::admission::blocking(move || -> Result<Value, RepoError> {
        let profiles = project_profiles_safe(state.dashboard.list().unwrap_or_default());
        let proxies = load_proxies_safe(&state.root);
        let result = search::search_workspace(&q, &profiles, &proxies);
        Ok(serde_json::to_value(result).map_err(io::Error::other)?)
    })
    .await
    {
        Ok(Ok(value)) => Json(value).into_response(),
        Ok(Err(error)) => profile_errors::storage(error),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error").into_response(),
    }
}

async fn cache_status(State(state): State<Arc<Profiles>>) -> Response {
    match super::admission::blocking(move || {
        let install_root = resolve_install_root(&state.root);
        cache_cleaner::inspect_caches(&install_root, &state.root)
    })
    .await
    {
        Ok(inventory) => Json(inventory).into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error").into_response(),
    }
}

async fn cache_clean(State(state): State<Arc<Profiles>>) -> Response {
    match super::admission::blocking(move || {
        let install_root = resolve_install_root(&state.root);
        cache_cleaner::clean_caches(&install_root, &state.root)
    })
    .await
    {
        Ok(Ok(result)) => Json(result).into_response(),
        Ok(Err(_)) => (StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error").into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Internal Server Error").into_response(),
    }
}

async fn catalog_summary() -> Response {
    match catalog::summary() {
        Ok(value) => Json(value).into_response(),
        Err(err) => catalog_error(err),
    }
}

async fn catalog_section(Path(name): Path<String>) -> Response {
    match catalog::section(&name) {
        Ok(value) => Json(value).into_response(),
        Err(err) => catalog_error(err),
    }
}

fn catalog_error(err: CatalogError) -> Response {
    match err {
        CatalogError::UnknownSection(msg) => profile_errors::detail(
            StatusCode::NOT_FOUND,
            format!("Unknown catalog section '{msg}'"),
        ),
        CatalogError::Json(_) | CatalogError::InitFailed => {
            profile_errors::detail(StatusCode::INTERNAL_SERVER_ERROR, err.to_string())
        }
    }
}
