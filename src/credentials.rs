use serde::Serialize;
use type_safe_onepassword_sdk_unofficial::{Item, ItemFieldType};

#[cfg(test)]
mod tests;

#[derive(Serialize)]
#[serde(rename_all = "PascalCase")]
pub(crate) struct CredentialOutput<'a> {
    version: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    access_key_id: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    secret_access_key: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    session_token: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    expiration: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    account_id: Option<&'a str>,
}

impl<'a> CredentialOutput<'a> {
    pub(crate) fn from_item(item: &'a Item) -> Result<Self, String> {
        Ok(Self {
            version: 1,
            access_key_id: get_field(item, "access_key_id"),
            secret_access_key: get_field(item, "secret_access_key"),
            session_token: get_field(item, "session_token"),
            expiration: get_field(item, "expiration")
                .map(unix_str_to_rfc3339)
                .transpose()?,
            account_id: get_field(item, "account_id"),
        })
    }
}

fn get_field<'a>(item: &'a Item, title: &str) -> Option<&'a str> {
    item.fields
        .iter()
        .find(|field| {
            field.title == title
                && matches!(
                    field.field_type,
                    ItemFieldType::Concealed | ItemFieldType::Text
                )
        })
        .map(|field| field.value.expose_secret())
}

fn unix_str_to_rfc3339(timestamp: &str) -> Result<String, String> {
    let seconds = timestamp
        .trim()
        .parse()
        .map_err(|e| format!("failed to convert unixtime str to unixtime int: {e}"))?;

    time::OffsetDateTime::from_unix_timestamp(seconds)
        .map_err(|e| format!("failed to convert unixtime int to datetime: {e}"))?
        .format(&time::format_description::well_known::Rfc3339)
        .map_err(|e| format!("failed to format RFC3339: {e}"))
}
