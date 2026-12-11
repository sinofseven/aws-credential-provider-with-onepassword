use std::process::ExitCode;

use clap::{Parser, Subcommand};

mod config;
mod get;

#[derive(Parser)]
#[command(about = "Provide AWS credentials from 1Password")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Get AWS credentials from a 1Password item.
    Get(get::Args),
    /// Inspect the configuration.
    Config {
        #[command(subcommand)]
        command: config::Command,
    },
}

pub(crate) fn run() -> Result<(), String> {
    match Cli::parse().command {
        Command::Get(args) => args.run(),
        Command::Config { command } => command.run(),
    }
}
