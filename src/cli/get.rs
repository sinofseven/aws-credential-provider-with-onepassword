use crate::config::Configure;
use serde::Serialize;
use type_safe_onepassword_sdk_unofficial::{Client, Item, ItemFieldType, ItemId, VaultId};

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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
}

impl Args {
    pub(super) fn run(self) -> Result<(), String> {
        let config = Configure::load()?;
        let options = self.resolve_options(&config)?;

        let item = get_onepassword_item(&options)?;
        let credential_output = build_credential_output(&item)?;
        let text = serde_json::to_string(&credential_output)
            .map_err(|e| format!("failed to serialize credential output: {e}"))?;
        println!("{text}");

        Ok(())
    }

    fn resolve_options(self, config: &Configure) -> Result<ResolvedOptions, String> {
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

fn get_onepassword_item(options: &ResolvedOptions) -> Result<Item, String> {
    let mut client = Client::builder(&options.account_id)
        .integration_name("aws-credential-provider-with-onepassword")
        .build()
        .map_err(|e| format!("failed to create 1Password Client: {e}"))?;
    client
        .items()
        .get(
            &VaultId::new(&options.vault_id),
            &ItemId::new(&options.item_id),
        )
        .map_err(|e| format!("failed to get 1Password item: {e}"))
}

fn build_credential_output(item: &Item) -> Result<CredentialOutput, String> {
    let access_key_id = get_field(item, "access_key_id");
    let secret_access_key = get_field(item, "secret_access_key");
    let session_token = get_field(item, "session_token");
    let raw_expiration = get_field(item, "expiration");
    let account_id = get_field(item, "account_id");

    let expiration = if let Some(raw) = raw_expiration {
        Some(unix_str_to_rfc3339(&raw)?)
    } else {
        None
    };

    Ok(CredentialOutput {
        version: 1,
        access_key_id: access_key_id,
        secret_access_key: secret_access_key,
        session_token: session_token,
        expiration: expiration,
        account_id: account_id,
    })
}

fn get_field(item: &Item, title: &str) -> Option<String> {
    item.fields
        .iter()
        .find(|field| {
            field.title == title
                && (field.field_type == ItemFieldType::Concealed
                    || field.field_type == ItemFieldType::Text)
        })
        .map(|field| field.value.expose_secret().into())
}

fn unix_str_to_rfc3339(s: &str) -> Result<String, String> {
    let secs: i64 = s
        .trim()
        .parse()
        .map_err(|e| format!("failed to convert unixtime str to unixtime int: {e}"))?;

    let dt = time::OffsetDateTime::from_unix_timestamp(secs)
        .map_err(|e| format!("failed to convert unixtime int to datetime: {e}"))?;

    dt.format(&time::format_description::well_known::Rfc3339)
        .map_err(|e| format!("failed to format RFC3339: {e}"))
}
