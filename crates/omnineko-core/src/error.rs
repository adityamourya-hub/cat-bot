use thiserror::Error;

#[derive(Error, Debug)]
pub enum OmniNekoError {
    #[error("redaction failed: {0}")]
    Redaction(String),

    #[error("invalid config: {0}")]
    Config(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),

    #[error("regex error: {0}")]
    Regex(#[from] regex::Error),

    #[error("eyes error: {context}")]
    Eyes { context: String },
    #[error("storage error: {context}")]
    Storage { context: String },
    #[error("brain offline: {context}")]
    Brain { context: String },

    #[error("flow error: {0}")]
    Flow(String),

    #[error("permission denied: {0}")]
    Permission(String),

    #[error("unknown error: {0}")]
    Unknown(String),
}

pub type Result<T> = std::result::Result<T, OmniNekoError>;
