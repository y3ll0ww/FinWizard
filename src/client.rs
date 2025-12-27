use std::sync::Arc;

use reqwest::Proxy;
use serde::de::DeserializeOwned;
use tokio::sync::Mutex;

use crate::{
    client::{
        error::FinWizError,
        screener::Screener,
        statements::{
            BalanceSheet, CashFlowStatement, IncomeStatement, NoStatement, Statement, Statements,
        },
    },
    dispatch::Dispatcher,
    progress::ProgressManager,
};

pub mod error;
pub mod file;
pub mod headers;
pub mod page;
pub mod quote;
pub mod screener;
pub mod statements;

const FINWIZARD_BASE_URL: &str = "https://finviz.com/";

pub struct FinWizard {
    client: reqwest::Client,
    pub screener: Option<Screener>,
    progress: Arc<Mutex<ProgressManager>>,
}

impl Dispatcher for FinWizard {
    fn base_url() -> String {
        FINWIZARD_BASE_URL.to_string()
    }

    fn client(&self) -> reqwest::Client {
        self.client.clone()
    }
}

impl FinWizard {
    pub fn new(socks5: &str, progress: Arc<Mutex<ProgressManager>>) -> Result<Self, FinWizError> {
        Ok(FinWizard {
            client: reqwest::Client::builder()
                .proxy(Proxy::all(format!(
                    "socks5://{}",
                    socks5.replace("socks5://", "")
                ))?)
                .danger_accept_invalid_certs(true)
                .build()?,
            screener: None,
            progress,
        })
    }

    pub async fn collect_data(&mut self, file_name: Option<&str>) -> Result<(), FinWizError> {
        // Set screener object to be used as reference for statement collection
        self.screener = Some(match file_name {
            Some(file_name) => Screener::from_file(file_name)?,
            None => self.create_screener().await?,
        });

        // Start collection of financial statements
        self.collect_financial_statements().await
    }

    async fn create_screener(&mut self) -> Result<Screener, FinWizError> {
        // Do the initial request
        let doc = self
            .dispatch_html(&Screener::base_url(), headers::screener())
            .await?;

        // Create a new screener object
        let mut screener = Screener::new(doc)?;

        // Collect quotes until on the last page
        while !screener.on_last_page() {
            // Iterate the selected page
            screener.next_page();

            // Get a response for the next page
            let response = self
                .dispatch_html(&screener.get_url(), headers::screener())
                .await?;

            // Update the screener
            screener.update(response)?;
        }

        tracing::info!("Successfully collected {} quotes", screener.total);

        // Save to a file
        screener.save()?;
        Ok(screener)
    }

    async fn collect_financial_statements(&mut self) -> Result<(), FinWizError> {
        // Take the screener out of self
        let mut screener = self.screener.take().ok_or(FinWizError::MissingScreener)?;

        tracing::info!("Start collecting {} quotes", screener.total);

        // Iterate through the quotes
        for (index, quote) in screener.quotes.iter_mut().enumerate() {
            let quote_id = format!("{} ({} of {})", quote.ticker, index + 1, screener.total);

            // Check if ticker should be skipped
            if self.skip_ticker(&quote.ticker).await {
                tracing::trace!("Skipping quote {quote_id}");
                continue;
            }

            // Activate the progress manager after the first match
            self.progress.lock().await.activate();

            // Collect variables used in logs
            tracing::debug!("Scraping statements for {quote_id}");

            // Clone the referrer link to be used in headers
            let link = quote.link.clone();

            // Get the income statement
            let income_statement = self
                .collect_statement::<IncomeStatement>(quote.income_statement_url(), &link)
                .await?;

            // Skip early if no income statement is found
            if income_statement.is_none() {
                tracing::warn!("No statements for {quote_id}");
                // Update the progress with the latest checked ticker
                self.update_progress(&quote.ticker, true).await;
                continue;
            }

            // Get the balanace sheet
            let balance_sheet = self
                .collect_statement::<BalanceSheet>(quote.balance_sheet_url(), &link)
                .await?;

            // Get the cash flow statement
            let cash_flow_statement = self
                .collect_statement::<CashFlowStatement>(quote.cash_flow_statement(), &link)
                .await?;

            // Add statements to the quote
            quote.statements = Some(Statements {
                income_statement,
                balance_sheet,
                cash_flow_statement,
            });

            tracing::info!("Statements collected for {quote_id}");

            // Save the quote to a file
            quote.save()?;

            // Update the progress with the latest saved file
            self.update_progress(&quote.ticker, false).await;
        }

        // Put back the screener
        self.screener = Some(screener);

        Ok(())
    }

    async fn collect_statement<S: DeserializeOwned>(
        &self,
        endpoint: String,
        link: &str,
    ) -> Result<Option<Statement<S>>, FinWizError> {
        // Get the statement
        let response = self.dispatch(&endpoint, headers::statement(link)).await?;

        // Try to deserialize it into a statement object
        match serde_json::from_str::<Statement<S>>(&response) {
            Ok(statement) => Ok(Some(statement)),
            Err(e) => {
                // See if there's an error response indicating there
                // are no financial statements for this quote
                if serde_json::from_str::<NoStatement>(&response).is_ok() {
                    return Ok(None);
                }

                // Otherwise, return an error
                Err(FinWizError::from(e))
            }
        }
    }

    async fn skip_ticker(&self, ticker: &str) -> bool {
        // Lock the progress manager
        let progress_guard = self.progress.lock().await;

        match progress_guard.is_active() {
            // Should not be skipped if the progress manager is active
            true => return false,
            // Should not be skipped if the tickers match
            false => return !progress_guard.ticker_matches(ticker),
        }
    }

    async fn update_progress(&self, ticker: &str, skipped: bool) {
        // Lock the progress manager
        let mut progress_guard = self.progress.lock().await;

        // Make required changes
        progress_guard.increment(skipped);
        progress_guard.set_latest_ticker(ticker);
    }
}
