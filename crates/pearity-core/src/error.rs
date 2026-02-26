use thiserror::Error;

#[derive(Debug, Error)]
pub enum PearityError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Object not found: {hash}")]
    ObjectNotFound { hash: String },

    #[error("Run not found: {id}")]
    RunNotFound { id: String },

    #[error("Ref not found: {path}")]
    RefNotFound { path: String },

    #[error("Invalid hash: {raw}")]
    InvalidHash { raw: String },

    #[error("Config error: {0}")]
    Config(String),

    #[error("Capability violation: {0}")]
    CapabilityViolation(String),

    #[error("Diff error: {0}")]
    Diff(String),

    #[error("Replay error: {0}")]
    Replay(String),

    #[error("TOML deserialization error: {0}")]
    TomlDe(#[from] toml::de::Error),

    #[error("TOML serialization error: {0}")]
    TomlSer(#[from] toml::ser::Error),

    #[error(transparent)]
    Other(#[from] anyhow::Error),
}

pub type Result<T> = std::result::Result<T, PearityError>;
