use std::path::PathBuf;

pub fn resolve_config_dir() -> Result<PathBuf, String> {
    dirs::home_dir()
        .map(|p| p.join(".config/aws-credential-provider-with-onepassword"))
        .ok_or("failed to resolve Home directory".into())
}

pub fn resolve_config_file() -> Result<PathBuf, String> {
    resolve_config_dir().map(|p| p.join("config.toml"))
}