#[derive(Debug, thiserror::Error)]
pub enum ProviderError {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("API error from {provider}: status={status}, body={body}")]
    ApiError { provider: String, status: u16, body: String },
    #[error("Preset not found: {name}")]
    PresetNotFound { name: String },
    #[error("Provider not configured: {name}")]
    ProviderNotConfigured { name: String },
    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("Core error: {0}")]
    Core(#[from] pearity_core::PearityError),
    #[error("{0}")]
    Other(String),
}

pub type Result<T> = std::result::Result<T, ProviderError>;
