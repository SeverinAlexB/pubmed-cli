use serde::Deserialize;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub email: Option<String>,
    pub api_key: Option<String>,
    pub no_cache: bool,
    pub json_output: bool,
    pub cache_dir: PathBuf,
}

#[derive(Debug, Deserialize, Default)]
struct ConfigFile {
    email: Option<String>,
    api_key: Option<String>,
}

impl AppConfig {
    pub fn load(
        email: Option<String>,
        api_key: Option<String>,
        no_cache: bool,
        json_output: bool,
    ) -> Self {
        let cache_dir = dirs::cache_dir()
            .unwrap_or_else(|| PathBuf::from(".cache"))
            .join("pubmed-cli");

        let config_dir = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from(".config"))
            .join("pubmed-cli");

        let file_config = load_config_file(&config_dir);

        // Priority: CLI flags > env vars > config file
        let email_env = std::env::var("NCBI_EMAIL").ok();
        let api_key_env = std::env::var("NCBI_API_KEY").ok();

        let email = email.or(email_env).or(file_config.email);
        let api_key = api_key.or(api_key_env).or(file_config.api_key);

        if email.is_none() {
            eprintln!("Warning: No email configured. NCBI policy requires a contact email.");
            eprintln!("  Set NCBI_EMAIL env var or add email to ~/.config/pubmed-cli/config.toml");
        }

        AppConfig {
            email,
            api_key,
            no_cache,
            json_output,
            cache_dir,
        }
    }
}

fn load_config_file(config_dir: &Path) -> ConfigFile {
    let config_path = config_dir.join("config.toml");
    if config_path.exists() {
        match std::fs::read_to_string(&config_path) {
            Ok(content) => toml::from_str(&content).unwrap_or_default(),
            Err(_) => ConfigFile::default(),
        }
    } else {
        ConfigFile::default()
    }
}
