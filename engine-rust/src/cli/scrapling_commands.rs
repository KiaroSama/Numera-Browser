//! CLI definitions and execution for the 17-tool Scrapling v0.5.4 registry.
use super::{
    application::Application,
    definitions::{leaf, option, positional},
    profile_commands::Outcome,
};
use crate::{integrations::scrapling_tools, storage::repo::RepoError};
use clap::Command;
use serde_json::{Map, Value, json};

pub(super) fn subcommands() -> Vec<Command> {
    vec![
        leaf(
            "tools",
            "List all 17 Scrapling v0.5.4 tools grouped by category with status and schemas",
        ),
        leaf(
            "run",
            "Run one of the 17 Scrapling v0.5.4 tools with validated JSON arguments",
        )
        .arg(positional("tool", "Exact Scrapling tool name"))
        .arg(
            option(
                "args",
                "args",
                "JSON object containing tool arguments (default: {})",
            )
            .visible_alias("input"),
        )
        .arg(option(
            "origin",
            "origin",
            "Explicit authorized HTTP(S) origin for URL-based tools",
        )),
    ]
}

pub(super) fn execute(
    app: &Application<'_>,
    args: &Map<String, Value>,
    cancelled: impl FnMut() -> bool,
) -> Result<Outcome, RepoError> {
    match args.get("scrapling_command").and_then(Value::as_str) {
        Some("tools") => Ok(Outcome {
            exit: 0,
            payload: scrapling_tools::list_catalog(app.root),
        }),
        Some("run") => {
            let Some(tool) = args.get("tool").and_then(Value::as_str) else {
                return Ok(Outcome::failed("Provide an exact Scrapling tool name"));
            };
            let raw_args = args.get("args").and_then(Value::as_str).unwrap_or("{}");
            let parsed_args: Map<String, Value> = match serde_json::from_str::<Value>(raw_args) {
                Ok(Value::Object(map)) => map,
                _ => {
                    return Ok(Outcome {
                        exit: 1,
                        payload: json!({
                            "ok": false,
                            "tool": tool,
                            "failure_code": "invalid_arguments",
                            "error": "Provide a valid JSON object for --args",
                        }),
                    });
                }
            };
            let origin = args.get("origin").and_then(Value::as_str);
            let result =
                scrapling_tools::dispatch(app.root, tool, parsed_args, origin, None, cancelled)?;
            let exit = match result.status.as_str() {
                "succeeded" => 0,
                "cancelled" => 130,
                "outcome_unknown" => 4,
                _ => 1,
            };
            let payload = serde_json::to_value(result).map_err(std::io::Error::other)?;
            Ok(Outcome { exit, payload })
        }
        _ => Ok(Outcome::failed("Unknown Scrapling tool command")),
    }
}
