use super::{
    automation_routes::{automation, result},
    profile_routes::Profiles,
};
use crate::integrations::{
    scrapling, scrapling_tools, scrapling_updates, worker_protocol::ExtractRequest,
};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post, put},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::sync::Arc;

pub(super) fn routes(state: Arc<Profiles>) -> Router {
    Router::new()
        .route("/api/integrations/scrapling/status", get(status))
        .route("/api/integrations/scrapling/extract", post(extract))
        .route("/api/scrapling/tools", get(scrapling_tool_list))
        .route("/api/scrapling/tools/{name}", post(scrapling_tool_run))
        .route("/api/profiles/{id}/pages", get(pages))
        .route(
            "/api/integrations/scrapling/extractions/{job_id}/cancel",
            post(cancel),
        )
        .route("/api/integrations/scrapling/updates/check", post(check))
        .route("/api/integrations/scrapling/updates/apply", post(apply))
        .route("/api/integrations/scrapling/updates/config", put(config))
        .route("/api/providers/numera-core-v2", get(core_v2))
        .route("/api/profiles/{id}/capabilities", get(capabilities))
        .route("/api/profiles/{id}/effective-identity", get(identity))
        .route(
            "/api/profiles/{id}/effective-identity/regenerate",
            post(regenerate_identity),
        )
        .layer(DefaultBodyLimit::max(8 * 1024))
        .with_state(state)
}

async fn status(State(state): State<Arc<Profiles>>) -> Response {
    blocking(move || Ok(scrapling_updates::status(&state.root)?)).await
}
async fn scrapling_tool_list(State(state): State<Arc<Profiles>>) -> Response {
    blocking(move || Ok(scrapling_tools::list_catalog(&state.root))).await
}
async fn scrapling_tool_run(
    State(state): State<Arc<Profiles>>,
    Path(name): Path<String>,
    body: Result<Json<Value>, axum::extract::rejection::JsonRejection>,
) -> Response {
    let Json(value) = match body {
        Ok(value) => value,
        Err(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({
                    "ok": false,
                    "tool": name,
                    "failure_code": "invalid_arguments",
                    "error": "Request body must be a valid JSON object",
                })),
            )
                .into_response();
        }
    };
    let Some(object) = value.as_object() else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "ok": false,
                "tool": name,
                "failure_code": "invalid_arguments",
                "error": "Request body must be a JSON object",
            })),
        )
            .into_response();
    };
    let explicit_origin = object
        .get("origin")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let deadline_ms = object.get("deadline_ms").and_then(Value::as_u64);
    let args = match object.get("args") {
        Some(Value::Object(nested)) => nested.clone(),
        Some(_) => {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({
                    "ok": false,
                    "tool": name,
                    "failure_code": "invalid_arguments",
                    "error": "The 'args' field must be a JSON object",
                })),
            )
                .into_response();
        }
        None => {
            let mut flat = object.clone();
            flat.remove("deadline_ms");
            flat
        }
    };
    match super::admission::blocking(move || {
        scrapling_tools::dispatch(
            &state.root,
            &name,
            args,
            explicit_origin.as_deref(),
            deadline_ms,
            || false,
        )
    })
    .await
    {
        Ok(Ok(response)) => {
            let status = match response.failure_code.as_deref() {
                None if response.ok => StatusCode::OK,
                Some("tool_not_found") => StatusCode::NOT_FOUND,
                Some("invalid_arguments") => StatusCode::BAD_REQUEST,
                Some("origin_denied" | "http_policy_denied") => StatusCode::FORBIDDEN,
                Some("session_missing" | "profile_busy" | "cancelled") => StatusCode::CONFLICT,
                Some("runtime_invalid" | "fetchers_missing" | "session_unsupported") => {
                    StatusCode::SERVICE_UNAVAILABLE
                }
                Some("timeout") => StatusCode::GATEWAY_TIMEOUT,
                _ => StatusCode::BAD_GATEWAY,
            };
            (
                status,
                [(axum::http::header::CACHE_CONTROL, "no-store")],
                Json(response),
            )
                .into_response()
        }
        Ok(Err(error)) => result(Err(error)),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
async fn pages(State(state): State<Arc<Profiles>>, Path(id): Path<String>) -> Response {
    blocking(move || Ok(automation(&state).list_pages(&id)?)).await
}

async fn extract(
    State(state): State<Arc<Profiles>>,
    Json(input): Json<ExtractRequest>,
) -> Response {
    match super::admission::blocking(move || {
        scrapling::extract(&state.root, &automation(&state), input, || false)
    })
    .await
    {
        Ok(Ok(response)) => {
            let status = if response.failure_code
                == Some(crate::integrations::worker_protocol::Failure::CdpUnsupported)
            {
                StatusCode::UNPROCESSABLE_ENTITY
            } else {
                StatusCode::OK
            };
            (
                status,
                [(axum::http::header::CACHE_CONTROL, "no-store")],
                Json(response),
            )
                .into_response()
        }
        Ok(Err(error)) => result(Err(error)),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
async fn check(State(state): State<Arc<Profiles>>) -> Response {
    blocking(move || Ok(scrapling_updates::check(&state.root)?)).await
}
async fn cancel(State(state): State<Arc<Profiles>>, Path(job_id): Path<String>) -> Response {
    // Cancellation must remain reachable while extraction admission slots are occupied.
    match crate::integrations::extraction_control::cancel(&state.root, &job_id) {
        Ok(()) => (
            StatusCode::ACCEPTED,
            Json(json!({"job_id":job_id,"cancel_requested":true})),
        )
            .into_response(),
        Err(error) => result(Err(error.into())),
    }
}
async fn apply(State(state): State<Arc<Profiles>>) -> Response {
    blocking(move || Ok(scrapling_updates::apply(&state.root, || false)?)).await
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    auto_update: bool,
}
async fn config(State(state): State<Arc<Profiles>>, Json(input): Json<Config>) -> Response {
    blocking(move || {
        Ok(scrapling_updates::config(
            &state.root,
            Some(input.auto_update),
        )?)
    })
    .await
}
async fn capabilities(State(state): State<Arc<Profiles>>, Path(id): Path<String>) -> Response {
    blocking(move || {
        crate::browser::profile_inspection::capabilities(
            &state.engine,
            &id,
            crate::native_entry::now()?,
        )
    })
    .await
}
async fn identity(State(state): State<Arc<Profiles>>, Path(id): Path<String>) -> Response {
    identity_response(state, id, false).await
}
async fn regenerate_identity(
    State(state): State<Arc<Profiles>>,
    Path(id): Path<String>,
) -> Response {
    identity_response(state, id, true).await
}
async fn identity_response(state: Arc<Profiles>, id: String, regenerate: bool) -> Response {
    blocking(move || {
        crate::browser::profile_inspection::identity(
            &state.engine,
            &state.host,
            &id,
            crate::native_entry::now()?,
            regenerate,
        )
    })
    .await
}
async fn core_v2() -> Json<crate::browser::providers::numera_core_v2::CoreV2Descriptor> {
    Json(crate::browser::providers::numera_core_v2::describe_status())
}
async fn blocking(
    work: impl FnOnce() -> Result<Value, crate::storage::repo::RepoError> + Send + 'static,
) -> Response {
    match super::admission::blocking(work).await {
        Ok(outcome) => result(outcome),
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
