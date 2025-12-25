use reqwest::Proxy;
use serde::de::DeserializeOwned;

use crate::{
    client::{
        error::FinWizError,
        screener::Screener,
        statements::{
            BalanceSheet, CashFlowStatement, IncomeStatement, NoStatement, Statement, Statements,
        },
    },
    dispatch::Dispatcher,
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
    pub fn new(socks5: &str) -> Result<Self, FinWizError> {
        Ok(FinWizard {
            client: reqwest::Client::builder()
                .proxy(Proxy::all(format!(
                    "socks5://{}",
                    socks5.replace("socks5://", "")
                ))?)
                .danger_accept_invalid_certs(true)
                .build()?,
            screener: None,
        })
    }

    pub async fn scrape(&mut self) -> Result<(), FinWizError> {
        // Scrape the quotes from the screener page
        self.collect_quotes().await?;

        // Print success message
        if let Some(screener) = self.screener.as_ref() {
            tracing::info!("Successfully collected {} quotes", screener.total);
        }

        // Collect financial statements
        self.collect_financial_statements().await?;
        Ok(())
    }

    pub async fn scrape_from_file(&mut self, file_name: &str) -> Result<(), FinWizError> {
        self.screener = Some(Screener::from_file(file_name)?);
        self.collect_financial_statements().await?;
        Ok(())
    }

    async fn collect_quotes(&mut self) -> Result<(), FinWizError> {
        // Do the initial request
        let doc = self
            .dispatch_html(&Screener::base_url(), headers::screener())
            .await?;

        // Create a new screener object
        let mut screener = Screener::new(doc)?;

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

        tracing::info!("All quotes collected for screener");

        // Save to a file
        screener.save()?;

        // Add the screener
        self.screener = Some(screener);
        Ok(())
    }

    async fn collect_financial_statements(&mut self) -> Result<(), FinWizError> {
        // Take the screener out of self
        let mut screener = self.screener.take().ok_or(FinWizError::MissingScreener)?;

        tracing::info!("Start collecting {} quotes", screener.total);

        // Iterate through the quotes
        for (index, quote) in screener.quotes.iter_mut().enumerate() {
            // Collect variables used in logs
            let quote_id = format!("{} ({} of {})", quote.ticker, index + 1, screener.total);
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
}
