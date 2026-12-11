use crate::config::Configure;
use serde::Serialize;
use type_safe_onepassword_sdk_unofficial::{Client, ItemId, VaultId};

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

struct ResolvedOptions {
    account_id: String,
    vault_id: String,
    item_id: String,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct CredentialOutput {
    pub version: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub access_key_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub secret_access_key: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expiration: Option<String>,
}

impl Args {
    pub(super) fn run(self) -> Result<(), String> {
        let config = Configure::load()?;
        let _options = self.resolve_option(&config)?;
        unimplemented!()
    }

    fn resolve_option(self, config: &Configure) -> Result<ResolvedOptions, String> {
        let alias = self
            .alias_name
            .as_deref()
            .and_then(|name| config.resolve(name));
        let account_id = self.account_id.or_else(|| alias?.account_id.clone());
        let vault_id = self.vault_id.or_else(|| alias?.vault_id.clone());
        let item_id = self.item_id.or_else(|| alias?.item_id.clone());

        match (account_id, vault_id, item_id) {
            (Some(account_id), Some(vault_id), Some(item_id)) => Ok(ResolvedOptions {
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
