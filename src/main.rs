use tracing_subscriber::EnvFilter;

use crate::{client::error::FinWizError, proxy::ProxyClient};

pub mod client;
pub mod dispatch;
pub mod progress;
pub mod proxy;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::new("info,finwiz=trace"))
        .with_file(true)
        .with_line_number(true)
        .init();

    match run(Some("2025-12-26_screener")).await {
        Ok(success) => tracing::info!("{success}"),
        Err(error) => tracing::error!("{error}"),
    }
}

async fn run(optional_file: Option<&str>) -> Result<String, FinWizError> {
    ProxyClient::new().await?.scrape(optional_file).await
}
