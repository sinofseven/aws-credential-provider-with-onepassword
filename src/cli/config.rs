use crate::config::path;

#[derive(clap::Subcommand)]
pub(super) enum Command {
    /// Print the configuration file path.
    Path,
}

impl Command {
    pub(super) fn run(self) -> Result<(), String> {
        match self {
            Self::Path => {
                println!("{}", path()?.display());
                Ok(())
            }
        }
    }
}
