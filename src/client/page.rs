use scraper::{Html, Selector};

use crate::client::error::FinWizError;

const ID_PAGE_SELECT: &str = "#pageSelect";

#[derive(Debug)]
pub struct Page {
    pub value: String,
    pub selected: bool,
}

pub fn parse_pages(doc: &Html) -> Result<Vec<Page>, FinWizError> {
    let page_select = Selector::parse(ID_PAGE_SELECT)?;
    let option_select = Selector::parse("option")?;

    let mut pages = Vec::new();

    if let Some(element) = doc.select(&page_select).next() {
        for option in element.select(&option_select) {
            pages.push(Page {
                value: option.value().attr("value").unwrap().to_string(),
                selected: option.value().attr("selected").is_some(),
            });
        }
    }

    Ok(pages)
}
