pub(crate) mod extraction_control;
pub mod scrapling;
pub mod scrapling_tools;
pub mod scrapling_updates;
pub mod worker_protocol;

use crate::{
    browser::automation::{Automation, invalid},
    storage::repo::RepoError,
};
use serde_json::{Map, Value};
use std::path::Path;

pub(crate) fn scrapling_command(
    root: &Path,
    browser: &Automation<'_>,
    args: &Map<String, Value>,
    cancelled: impl FnMut() -> bool,
) -> Result<Value, RepoError> {
    let text = |name| args.get(name).and_then(Value::as_str);
    let operation = if text("command") == Some("extract") {
        Some("extract")
    } else {
        text("scrapling_command")
    };
    Ok(match operation {
        Some("status") => scrapling_updates::status(root)?,
        Some("tools") => scrapling_tools::list_catalog(root),
        Some("run") => {
            let tool =
                text("tool").ok_or_else(|| invalid("Provide an exact Scrapling tool name"))?;
            let raw_args = text("args").unwrap_or("{}");
            let parsed_args: Map<String, Value> = match serde_json::from_str::<Value>(raw_args) {
                Ok(Value::Object(map)) => map,
                _ => return Err(invalid("Provide a valid JSON object for --args").into()),
            };
            let result = scrapling_tools::dispatch(
                root,
                tool,
                parsed_args,
                text("origin"),
                None,
                cancelled,
            )?;
            serde_json::to_value(result).map_err(std::io::Error::other)?
        }
        Some("extract") => {
            let fields = extraction_fields(args);
            let request = serde_json::from_value(Value::Object(fields))
                .map_err(|_| invalid("Invalid extraction request"))?;
            serde_json::to_value(scrapling::extract(root, browser, request, cancelled)?)
                .map_err(std::io::Error::other)?
        }
        Some("update") => match text("update_command") {
            Some("check") => scrapling_updates::check(root)?,
            Some("apply") => scrapling_updates::apply(root, cancelled)?,
            Some("config") => {
                scrapling_updates::config(root, text("auto_update").map(|value| value == "true"))?
            }
            _ => return Err(invalid("Unknown Scrapling update command").into()),
        },
        _ => return Err(invalid("Unknown Scrapling command").into()),
    })
}

pub(crate) fn extraction_fields(args: &Map<String, Value>) -> Map<String, Value> {
    [
        "schema_version",
        "job_id",
        "profile_id",
        "mode",
        "origin",
        "url",
        "selector",
        "selectors",
        "max_bytes",
        "deadline_ms",
        "page_ref",
        "base_url",
        "new_context",
        "extract_links",
        "adaptive",
        "pierce_shadow",
        "load_dom",
    ]
    .into_iter()
    .filter_map(|field| {
        args.get(field)
            .filter(|value| !value.is_null())
            .map(|value| (field.to_owned(), value.clone()))
    })
    .collect()
}

pub(crate) fn id() -> std::io::Result<String> {
    crate::storage::archive_paths::random_hex(16)
}
