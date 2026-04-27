use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default = "default_ollama_host")]
    pub ollama_host: String,
    #[serde(default = "default_model")]
    pub default_model: String,
    #[serde(default)]
    pub claws: ClawsConfig,
    #[serde(default)]
    pub eyes: EyesConfig,
    #[serde(default)]
    pub recall: RecallConfig,
    #[serde(default)]
    pub paths: PathConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ClawsConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub custom_patterns: Vec<String>,
    #[serde(default = "default_true")]
    pub luhn_check: bool,
    #[serde(default = "default_true")]
    pub token_shape_check: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EyesConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_screenpipe_path")]
    pub screenpipe_binary: String,
    #[serde(default = "default_snapshot_interval_secs")]
    pub snapshot_interval_secs: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RecallConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_embedding_model")]
    pub embedding_model: String,
    #[serde(default = "default_top_k")]
    pub top_k: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct PathConfig {
    #[serde(default = "default_data_dir")]
    pub data_dir: PathBuf,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            ollama_host: default_ollama_host(),
            default_model: default_model(),
            claws: ClawsConfig {
                enabled: true,
                custom_patterns: Vec::new(),
                luhn_check: true,
                token_shape_check: true,
            },
            eyes: EyesConfig {
                enabled: true,
                screenpipe_binary: default_screenpipe_path(),
                snapshot_interval_secs: default_snapshot_interval_secs(),
            },
            recall: RecallConfig {
                enabled: true,
                embedding_model: default_embedding_model(),
                top_k: default_top_k(),
            },
            paths: PathConfig {
                data_dir: default_data_dir(),
            },
        }
    }
}

fn default_ollama_host() -> String { "http://127.0.0.1:11434".into() }
fn default_model() -> String { "gemma3:4b".into() }
fn default_true() -> bool { true }
fn default_screenpipe_path() -> String { "screenpipe".into() }
fn default_snapshot_interval_secs() -> u64 { 5 }
fn default_embedding_model() -> String { "bge-small".into() }
fn default_top_k() -> usize { 10 }
fn default_data_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("omnineko")
}

pub fn load_config() -> crate::error::Result<Config> {
    let path = dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("omnineko")
        .join("config.toml");
    if path.exists() {
        let content = std::fs::read_to_string(&path)?;
        let cfg: Config = toml::from_str(&content)
            .map_err(|e| crate::error::OmniNekoError::Config(e.to_string()))?;
        Ok(cfg)
    } else {
        Ok(Config::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_roundtrip() {
        let cfg = Config::default();
        let s = toml::to_string(&cfg).unwrap();
        let parsed: Config = toml::from_str(&s).unwrap();
        assert_eq!(cfg.ollama_host, parsed.ollama_host);
        assert_eq!(cfg.default_model, parsed.default_model);
        assert!(parsed.claws.enabled);
        assert!(parsed.eyes.enabled);
        assert!(parsed.recall.enabled);
    }
}
