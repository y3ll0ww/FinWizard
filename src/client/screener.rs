use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};

use crate::client::{error::FinWizError, file::FileManager, page, quote};

const ID_SCREENER_TOTAL: &str = "#screener-total";

#[derive(Debug, Deserialize, Serialize)]
pub struct Screener {
    pub total: usize,
    pub quotes: Vec<quote::Quote>,
    #[serde(skip)]
    pub pages: Vec<page::Page>,
}

impl FileManager for Screener {}

impl Screener {
    pub fn base_url() -> String {
        "screener.ashx?v=111".to_string()
    }

    pub fn new(doc: Html) -> Result<Self, FinWizError> {
        Ok(Screener {
            total: parse_total_hits(&doc)?,
            quotes: quote::parse_quotes(&doc)
                .map_err(|e| FinWizError::ParseError(e.to_string()))?,
            pages: page::parse_pages(&doc)?,
        })
    }

    pub fn update(&mut self, doc: Html) -> Result<(), FinWizError> {
        self.quotes
            .extend(quote::parse_quotes(&doc).map_err(|e| FinWizError::ParseError(e.to_string()))?);

        Ok(())
    }

    pub fn on_last_page(&self) -> bool {
        match self.pages.last() {
            Some(page) => self.current_page() == page.value,
            None => true,
        }
    }

    pub fn get_url(&self) -> String {
        let current_page = self.current_page();

        match current_page.is_empty() {
            true => Self::base_url(),
            false => format!("{}&r={current_page}", Self::base_url()),
        }
    }

    pub fn next_page(&mut self) {
        // Find the index of the currently selected page
        let current_index = self.pages.iter().position(|page| page.selected);

        // Determine the next page index
        let next_index = match current_index {
            Some(index) if index + 1 < self.pages.len() => index + 1,
            _ => current_index.unwrap_or(0),
        };

        // Update selection
        for page in self.pages.iter_mut() {
            page.selected = false;
        }
        self.pages[next_index].selected = true;
    }

    fn current_page(&self) -> String {
        // If not pages return an empty string
        if self.pages.is_empty() {
            return String::new();
        }

        // Return the value of the selected page
        self.pages
            .iter()
            .find(|page| page.selected)
            .map(|page| page.value.clone())
            // Default to value of first page
            .unwrap_or_else(|| self.pages[0].value.clone())
    }
}

fn parse_total_hits(doc: &Html) -> Result<usize, FinWizError> {
    let screener_total = Selector::parse(ID_SCREENER_TOTAL)?;

    // Gives "#1 / xxx Total"
    let total_text = doc
        .select(&screener_total)
        .next()
        .ok_or(FinWizError::MissingField(ID_SCREENER_TOTAL))?
        .text()
        .collect::<String>();

    // Split on '/' and take the second part
    total_text
        .split('/')
        .nth(1) // second part
        .ok_or(FinWizError::MissingField(ID_SCREENER_TOTAL))?
        .chars()
        .filter(|ch| ch.is_ascii_digit())
        .collect::<String>()
        .parse::<usize>()
        .map_err(|e| FinWizError::ParseError(e.to_string()))
}
