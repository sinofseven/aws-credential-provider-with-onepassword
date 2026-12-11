use serde::Deserialize;

#[derive(Deserialize, Debug, Clone)]
pub struct Alias {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub account_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vault_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item_id: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Configure {
    #[serde(rename = "alias")]
    aliases: Vec<Alias>,
}

impl Configure {
    pub(crate) fn load() -> Result<Configure, String> {
        let path = crate::path::resolve_config_file()?;

        if !path.exists() {
            return Ok(Configure {
                aliases: Vec::new(),
            });
        }

        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("failed to config file: {e}"))?;

        let config =
            toml::from_str(&text).map_err(|e| format!("failed to deserialize config file: {e}"))?;

        Ok(config)
    }

    pub(crate) fn resolve(&self, name: &str) -> Option<&Alias> {
        self.aliases.iter().find(|alias| alias.name == name)
    }
}
