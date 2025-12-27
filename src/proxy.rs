use std::sync::Arc;

use reqwest::header::HeaderMap;
use tokio::sync::Mutex;

use crate::{
    client::{FinWizard, error::FinWizError},
    dispatch::Dispatcher,
    progress::ProgressManager,
};

const PROXY_CLIENT_BASE_URL: &str =
    "https://cdn.jsdelivr.net/gh/proxifly/free-proxy-list@main/proxies/protocols/socks5/data.txt";

pub struct ProxyClient {
    client: reqwest::Client,
    proxies: Vec<String>,
    progress: Arc<Mutex<ProgressManager>>,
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
            progress: Arc::new(Mutex::new(ProgressManager::default())),
        }
    }
}

impl ProxyClient {
    pub async fn new() -> Result<Self, FinWizError> {
        // Create a mutable default instance of self
        let mut proxy_client = Self::default();

        // Send request to page with list of proxies
        let response = proxy_client.dispatch("", HeaderMap::new()).await?;

        // Turn into a string vector and add to self
        proxy_client.proxies = response
            .lines()
            .map(|proxy| proxy.to_string())
            .collect::<Vec<String>>();

        tracing::trace!("Added {} proxies", proxy_client.proxies.len());

        Ok(proxy_client)
    }

    pub async fn scrape(&self, file: Option<&str>) -> Result<String, FinWizError> {
        self.progress.lock().await.set_start_time();

        // Iterate through the available proxies in the proxy list
        for (index, proxy) in self.proxies.iter().enumerate() {
            // Register a new proxy attempt in the progress manager
            self.progress.lock().await.new_proxy_attempt();

            tracing::info!(
                "Attempting next proxy ({}/{}): {proxy}",
                index + 1,
                self.proxies.len()
            );

            // Create a new finwizard using the proxy address and the progress manager
            match FinWizard::new(proxy, self.progress.clone())?
                .collect_data(file)
                .await
            {
                Ok(()) => return Ok(self.progress.lock().await.summary()),
                Err(e) => match e {
                    // Don't continue only if it's a file error
                    FinWizError::FileError(_) => return Err(e),
                    _ => tracing::error!("{e}"),
                },
            }
        }

        // Couldn't finish the process with the available proxies
        Err(FinWizError::OutOfProxies)
    }
}
