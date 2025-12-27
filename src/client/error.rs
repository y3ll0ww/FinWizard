use reqwest::StatusCode;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum FinWizError {
    #[error("Deserialize error: {0}")]
    Deserialize(#[from] serde_json::Error),

    #[error("File error: {0}")]
    FileError(#[from] std::io::Error),

    #[error("Missing field: {0}")]
    MissingField(&'static str),

    #[error("No screener configured, needed for this action")]
    MissingScreener,

    #[error("Out of proxies")]
    OutOfProxies,

    #[error("Error parsing: {0}")]
    ParseError(String),

    #[error("Error in request: {0}")]
    Request(#[from] reqwest::Error),

    #[error("Error response ({status}): {message}")]
    Response { status: StatusCode, message: String },

    #[error("Error in html document: {0}")]
    Scraper(#[from] scraper::error::SelectorErrorKind<'static>),
}
