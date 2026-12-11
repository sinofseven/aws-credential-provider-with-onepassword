use std::process::ExitCode;

#[derive(clap::Args)]
pub(super) struct Args {
    /// 1Password account ID.
    #[arg(long)]
    account_id: Option<String>,

    /// 1Password vault ID.
    #[arg(long)]
    vault_id: Option<String>,

    /// 1Password item ID.
    #[arg(long)]
    item_id: Option<String>,

    /// Alias name defined in the configuration file.
    #[arg(long)]
    alias_name: Option<String>,
}

impl Args {
    pub(super) fn run(self) -> Result<(), String> {
        unimplemented!()
    }
}
