use std::process::ExitCode;
use crate::path::resolve_config_file;

#[derive(clap::Subcommand)]
pub(super) enum Command {
    /// Print the configuration file path.
    Path,
}

impl Command {
    pub(super) fn run(self) -> Result<(), String> {
        match self {
            Self::Path => {
                let path = resolve_config_file()?;
                println!("{}", path.display());
                Ok(())
            }
        }
    }
}
