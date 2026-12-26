//! CLI definitions for the 17-tool Scrapling v0.5.4 registry.
use super::definitions::{leaf, option, positional};
use clap::Command;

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
