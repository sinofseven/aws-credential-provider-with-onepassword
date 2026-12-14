use serde::Deserialize;
use std::{fs, io::ErrorKind, path::PathBuf};

#[derive(Deserialize)]
pub(crate) struct Alias {
    name: String,
    pub(crate) account_id: Option<String>,
    pub(crate) vault_id: Option<String>,
    pub(crate) item_id: Option<String>,
}

#[derive(Default, Deserialize)]
pub(crate) struct Config {
    #[serde(rename = "alias")]
    aliases: Vec<Alias>,
}

pub(crate) fn path() -> Result<PathBuf, String> {
    dirs::home_dir()
        .map(|home| {
            home.join(".config")
                .join(env!("CARGO_PKG_NAME"))
                .join("config.toml")
        })
        .ok_or_else(|| "failed to resolve Home directory".into())
}

impl Config {
    pub(crate) fn load() -> Result<Self, String> {
        let text = match fs::read_to_string(path()?) {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => return Err(format!("failed to config file: {error}")),
        };

        toml::from_str(&text).map_err(|e| format!("failed to deserialize config file: {e}"))
    }

    pub(crate) fn alias(&self, name: &str) -> Option<&Alias> {
        self.aliases.iter().find(|alias| alias.name == name)
    }
}
