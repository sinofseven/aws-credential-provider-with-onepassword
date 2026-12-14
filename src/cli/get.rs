use crate::{config::Config, credentials::CredentialOutput, onepassword::ItemLocation};

#[cfg(test)]
mod tests;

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
        let location = self.resolve_item_location(Config::load)?;

        let item = location.fetch()?;
        let credential_output = CredentialOutput::from_item(&item)?;
        let text = serde_json::to_string(&credential_output)
            .map_err(|e| format!("failed to serialize credential output: {e}"))?;
        println!("{text}");

        Ok(())
    }

    fn resolve_item_location(
        self,
        load_config: impl FnOnce() -> Result<Config, String>,
    ) -> Result<ItemLocation, String> {
        let ids = match (self.account_id, self.vault_id, self.item_id) {
            explicit @ (Some(_), Some(_), Some(_)) => explicit,
            (account_id, vault_id, item_id) => {
                let config = load_config()?;
                let alias = self
                    .alias_name
                    .as_deref()
                    .and_then(|name| config.alias(name));
                (
                    account_id.or_else(|| alias?.account_id.clone()),
                    vault_id.or_else(|| alias?.vault_id.clone()),
                    item_id.or_else(|| alias?.item_id.clone()),
                )
            }
        };

        match ids {
            (Some(account_id), Some(vault_id), Some(item_id)) => Ok(ItemLocation {
                account_id,
                vault_id,
                item_id,
            }),
            (account_id, vault_id, item_id) => {
                let missing = [
                    ("account_id", account_id.is_none()),
                    ("vault_id", vault_id.is_none()),
                    ("item_id", item_id.is_none()),
                ]
                .into_iter()
                .filter_map(|(name, is_missing)| is_missing.then_some(name))
                .collect::<Vec<_>>()
                .join(", ");

                Err(format!(
                    "There are not enough values to subtract (missing: {missing})"
                ))
            }
        }
    }
}
