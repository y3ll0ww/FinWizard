use std::{
    fs::File,
    io::{Read, Write},
};

use chrono::Local;
use serde::{Serialize, de::DeserializeOwned};

use crate::client::{error::FinWizError, quote::Quote, screener::Screener};

const PATH_BASE: &str = "out";
const PATH_SCREENER: &str = "screeners";
const PATH_QUOTES: &str = "quotes";

impl Screener {
    pub fn from_file(file_name: &str) -> Result<Self, FinWizError> {
        let mut screener = Self::read_file(&format!(
            "{PATH_SCREENER}/{}.json",
            file_name.replace(".json", "")
        ))?;

        // Correct the total in case the file has been modified
        screener.total = screener.quotes.len();
        Ok(screener)
    }

    pub fn save(&self) -> Result<(), FinWizError> {
        self.write_file(
            PATH_SCREENER,
            &format!("{}_screener.json", Local::now().date_naive()),
        )
    }
}

impl Quote {
    pub fn save(&self) -> Result<(), FinWizError> {
        self.write_file(
            &format!("{}_{PATH_QUOTES}", Local::now().date_naive()),
            &self.ticker,
        )
    }
}

pub trait FileManager {
    fn read_file(path: &str) -> Result<Self, FinWizError>
    where
        Self: Sized + DeserializeOwned,
    {
        let full_path = format!("{PATH_BASE}/{path}");
        tracing::debug!("Reading file: {full_path}");

        // Open the file
        let mut file = File::open(full_path)?;

        // Read the contents of the file into a string
        let mut contents = String::new();
        file.read_to_string(&mut contents)?;

        // Deserialize the content into self
        serde_json::from_str(&contents).map_err(FinWizError::from)
    }

    fn write_file(&self, path: &str, file_name: &str) -> Result<(), FinWizError>
    where
        Self: Serialize,
    {
        let path = format!("{PATH_BASE}/{path}");
        let full_path = format!("{path}/{file_name}");

        tracing::debug!("Creating file: {full_path}");

        // Make sure the file path exists
        std::fs::create_dir_all(path)?;

        // Define the path and create a file
        let mut file = File::create(full_path)?;

        // Write the content to the file
        file.write_all(serde_json::to_string_pretty(&self)?.as_bytes())
            .map_err(FinWizError::from)
    }
}
