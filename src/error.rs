use thiserror::Error;

#[derive(Error, Debug)]
pub enum PubmedError {
    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),

    #[error("API error: {0}")]
    Api(String),

    #[error("XML parse error: {0}")]
    XmlParse(String),

    #[error("Rate limited by NCBI (429). Retries exhausted.")]
    RateLimited,

    #[error("Cache error: {0}")]
    Cache(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}
