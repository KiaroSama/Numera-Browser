//! Native command definitions shared by CLI parsing and automation reflection.
//! Command execution remains separate; this registry never forwards the Python app.
mod administration;
pub mod align_commands;
pub mod application;
pub mod attach_commands;
pub mod automation_output;
mod automation_registry;
mod browser;
mod bulk_commands;
pub mod cookie_commands;
pub mod cookie_output;
mod definitions;
mod display_tokens;
pub mod extension_commands;
pub mod extension_output;
mod fleet_commands;
pub mod fleet_output;
mod import_commands;
pub mod job_commands;
pub mod job_render;
pub mod launch_commands;
mod option_tokens;
pub mod output;
pub mod pool_commands;
pub mod pool_output;
mod positional_tokens;
mod presentation;
pub mod probe_commands;
pub mod probe_output;
pub mod profile_commands;
pub mod profile_output;
mod profiles;
pub mod reflection;
pub mod schedule_commands;
pub mod scrapling_commands;
pub mod settings_commands;
pub mod settings_output;
pub use crate::cli_v050 as v050_commands;
pub mod vault_commands;
pub mod warmup_commands;

use clap::{Arg, Command};
pub use definitions::Integer;
use definitions::{command, option};

pub fn registry() -> Command {
    let mut root = command("numera", "Browser fingerprint & profile manager.")
        .version(env!("CARGO_PKG_VERSION"))
        .disable_version_flag(true)
        .arg(
            Arg::new("version")
                .long("version")
                .action(clap::ArgAction::Version)
                .help("show program's version number and exit"),
        )
        .disable_help_subcommand(true)
        .subcommand_required(true)
        .arg(option(
            "data_dir",
            "data-dir",
            "Override the data directory (default: ~/.numera)",
        ))
        .arg(option(
            "password",
            "password",
            "Master password for the secrets vault (or set the NUMERA_PASSWORD env var)",
        ));
    // Preserve the source command ordering without a second automation registry.
    for command in profiles::primary() {
        root = root.subcommand(command);
    }
    for command in browser::commands() {
        root = root.subcommand(command);
    }
    for command in administration::commands()
        .into_iter()
        .chain(automation_registry::commands())
        .chain(crate::cli_v050::commands())
    {
        root = root.subcommand(command);
    }
    root = root.mut_subcommand("scrapling", |cmd| {
        cmd.subcommands(scrapling_commands::subcommands())
    });
    attach_examples(root, &[])
}

fn attach_examples(command: Command, prefix: &[String]) -> Command {
    let name = command.get_name().to_owned();
    let mut path = prefix.to_vec();
    if !prefix.is_empty() || name != "numera" {
        path.push(name);
    }
    if command.has_subcommands() {
        command.mut_subcommands(|sub| attach_examples(sub, &path))
    } else if command.get_after_help().is_some() || path.is_empty() {
        command
    } else {
        let mut example = format!("Example: numera-engine {}", path.join(" "));
        for arg in command.get_arguments() {
            if !arg.is_required_set() {
                continue;
            }
            if arg.is_positional() {
                example.push_str(&format!(" <{}>", arg.get_id()));
            } else if let Some(long) = arg.get_long() {
                example.push_str(&format!(" --{long} <value>"));
            }
        }
        if command
            .get_arguments()
            .any(|arg| arg.get_long() == Some("json"))
        {
            example.push_str(" --json");
        }
        command.after_help(example)
    }
}

pub fn parse<I, T>(arguments: I) -> Result<clap::ArgMatches, clap::Error>
where
    I: IntoIterator<Item = T>,
    T: Into<std::ffi::OsString> + Clone,
{
    let mut command = option_tokens::configure(registry());
    command.build();
    let arguments =
        option_tokens::normalize(&command, arguments.into_iter().map(Into::into).collect());
    let (arguments, extras) = positional_tokens::normalize(&command, arguments);
    let matches = match command.try_get_matches_from_mut(arguments.clone()) {
        Err(error) if error.kind() == clap::error::ErrorKind::UnknownArgument => {
            return Err(display_tokens::after_unknown(&command, &arguments).unwrap_or(error));
        }
        result => result?,
    };
    if extras {
        return Err(command.error(
            clap::error::ErrorKind::UnknownArgument,
            "unexpected positional arguments after an option",
        ));
    }
    Ok(matches)
}

pub(crate) fn agent(command: Command) -> Command {
    command
        .arg(
            Arg::new("json")
                .long("json")
                .action(clap::ArgAction::SetTrue)
                .help("Print the result as JSON on stdout (and nothing else)"),
        )
        .arg(
            Arg::new("detach")
                .long("detach")
                .action(clap::ArgAction::SetTrue)
                .help("Run in the background and print a job handle instead of blocking"),
        )
}
