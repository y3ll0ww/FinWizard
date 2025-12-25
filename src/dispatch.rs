use reqwest::header::HeaderMap;
use scraper::Html;

use crate::client::error::FinWizError;

#[async_trait::async_trait]
pub trait Dispatcher {
    fn base_url() -> String;
    fn client(&self) -> reqwest::Client;

    async fn dispatch_html(
        &self,
        endpoint: &str,
        header_map: HeaderMap,
    ) -> Result<Html, FinWizError> {
        // Parse the response document into the expected type
        Ok(Html::parse_document(
            &self.dispatch(endpoint, header_map).await?,
        ))
    }

    async fn dispatch(&self, endpoint: &str, header_map: HeaderMap) -> Result<String, FinWizError> {
        tracing::trace!("Dispatching request to: {endpoint}");

        // Send the GET request
        let response = self
            .client()
            .get(format!("{}{endpoint}", Self::base_url()))
            .headers(header_map)
            .send()
            .await?;

        // Extract the status code first
        let status = response.status();
        let message = response.text().await?;

        // Check the status code
        if !status.is_success() {
            return Err(FinWizError::Response { status, message });
        }

        // Return response body
        Ok(message)
    }
}
