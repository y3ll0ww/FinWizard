use reqwest::header::HeaderMap;

use crate::{
    client::{FinWizard, error::FinWizError},
    dispatch::Dispatcher,
};

const PROXY_CLIENT_BASE_URL: &str =
    "https://cdn.jsdelivr.net/gh/proxifly/free-proxy-list@main/proxies/protocols/socks5/data.txt";

pub struct ProxyClient {
    client: reqwest::Client,
    proxies: Vec<String>,
}

impl Dispatcher for ProxyClient {
    fn base_url() -> String {
        PROXY_CLIENT_BASE_URL.to_string()
    }

    fn client(&self) -> reqwest::Client {
        self.client.clone()
    }
}

impl Default for ProxyClient {
    fn default() -> Self {
        ProxyClient {
            client: reqwest::Client::builder()
                .danger_accept_invalid_certs(true)
                .build()
                .unwrap(),
            proxies: Vec::new(),
        }
    }
}

impl ProxyClient {
    pub async fn new() -> Result<Self, FinWizError> {
        let mut proxy_client = Self::default();
        proxy_client.get_proxies().await?;
        Ok(proxy_client)
    }

    pub async fn get_proxies(&mut self) -> Result<(), FinWizError> {
        // Send request to page with list of proxies
        let response = self.dispatch("", HeaderMap::new()).await?;

        // Turn into a string vector and add to self
        self.proxies = response
            .lines()
            .map(|proxy| proxy.to_string())
            .collect::<Vec<String>>();

        tracing::trace!("{} proxies added", self.proxies.len());

        Ok(())
    }

    pub async fn scrape(&self, file: Option<&str>) -> Result<(), FinWizError> {
        // Iterate through the available proxies in the proxy list
        for (index, proxy) in self.proxies.iter().enumerate() {
            tracing::info!(
                "Attempting next proxy ({}/{}): {proxy}",
                index + 1,
                self.proxies.len()
            );

            // Create a new finwizard using the proxy address
            let mut finwiz = FinWizard::new(proxy)?;

            // Scrape with or without a file
            let scrape_result = match file {
                Some(file_name) => finwiz.scrape_from_file(file_name).await,
                None => finwiz.scrape().await,
            };

            match scrape_result {
                Ok(()) => tracing::info!("Process completed"),
                Err(e) => {
                    tracing::error!("{e}");
                    if let FinWizError::IoError(_) = e {
                        break;
                    }
                }
            }
        }

        Ok(())
    }
}
