use tracing_subscriber::EnvFilter;

use crate::proxy::ProxyClient;

pub mod client;
pub mod dispatch;
pub mod proxy;

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::new("info,finwiz=trace"))
        .with_file(true)
        .with_line_number(true)
        .init();

    match ProxyClient::new().await {
        Ok(proxies) => {
            if let Err(e) = proxies.scrape(Some("2025-12-24_screener")).await {
                tracing::error!("{e}");
            }
        }
        Err(e) => tracing::error!("{e}"),
    }
}
