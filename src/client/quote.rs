use std::num::ParseIntError;

use scraper::{ElementRef, Html, Selector};
use serde::{Deserialize, Serialize};

use crate::client::{file::FileManager, statements::Statements};

#[derive(Debug, Deserialize, Serialize)]
pub struct Quote {
    no: usize,
    pub ticker: String,
    name: String,
    sector: String,
    industry: String,
    country: String,
    pub link: String,
    pub statements: Option<Statements>,
}

impl FileManager for Quote {}

impl Quote {
    fn new(tds: Vec<ElementRef<'_>>, link: String) -> Result<Self, ParseIntError> {
        Ok(Quote {
            no: tds[0].text().collect::<String>().trim().parse::<usize>()?,
            ticker: tds[1].text().collect::<String>().trim().to_string(),
            name: tds[2].text().collect::<String>().trim().to_string(),
            sector: tds[3].text().collect::<String>().trim().to_string(),
            industry: tds[4].text().collect::<String>().trim().to_string(),
            country: tds[5].text().collect::<String>().trim().to_string(),
            link,
            statements: None,
        })
    }

    pub fn income_statement_url(&self) -> String {
        format!("{}IA", self.endpoint())
    }

    pub fn balance_sheet_url(&self) -> String {
        format!("{}BA", self.endpoint())
    }

    pub fn cash_flow_statement(&self) -> String {
        format!("{}CA", self.endpoint())
    }

    fn endpoint(&self) -> String {
        format!("api/statement.ashx?t={}&so=F&s=", self.ticker)
    }
}

pub fn parse_quotes(doc: &Html) -> Result<Vec<Quote>, Box<dyn std::error::Error>> {
    let row_selector = Selector::parse("tr.styled-row").unwrap();
    let td_selector = Selector::parse("td").unwrap();
    let a_selector = Selector::parse("a").unwrap();

    let mut companies = Vec::new();

    for row in doc.select(&row_selector) {
        let tds: Vec<_> = row.select(&td_selector).collect();

        // Skip incomplete rows
        if tds.len() < 6 {
            continue;
        }

        // Extract the link
        let link = tds[1]
            .select(&a_selector)
            .next()
            .map(|a| a.value().attr("href").unwrap_or("").to_string())
            .unwrap_or_default();

        // Push a new quote
        companies.push(Quote::new(tds, link)?);
    }

    Ok(companies)
}
