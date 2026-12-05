use thiserror::Error;

/// Every failure the API layer can produce.
#[derive(Debug, Error)]
pub enum ApiError {
    #[error("network error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("invalid JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("stream closed by server: {0}")]
    StreamClosed(String),
    #[error("malformed stream event: {0}")]
    BadEvent(String),
}

pub type Result<T, E = ApiError> = std::result::Result<T, E>;
