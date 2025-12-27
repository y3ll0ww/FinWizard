use chrono::{DateTime, Local};

#[derive(Default)]
pub struct ProgressManager {
    latest_ticker: Option<String>,
    // Toggle for when it has already matched once
    active: bool,
    // Number of proxy attempts
    proxy_attempt: usize,
    // Number of collected quotes
    collected: usize,
    // Number of skipped quotes
    skipped: usize,
    // Start time of the process
    start_time: DateTime<Local>,
}

impl ProgressManager {
    pub fn set_start_time(&mut self) {
        self.start_time = Local::now();
    }

    pub fn new_proxy_attempt(&mut self) {
        // Increment the proxy attempts
        self.proxy_attempt += 1;
        // Deactivate since it's starting with a new proxy
        self.active = false;
    }

    pub fn activate(&mut self) {
        self.active = true;
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn ticker_matches(&self, ticker: &str) -> bool {
        if let Some(latest_ticker) = &self.latest_ticker {
            return latest_ticker == ticker;
        }

        // If latest ticker is none, start
        true
    }

    pub fn set_latest_ticker(&mut self, new_ticker: &str) {
        self.latest_ticker = Some(new_ticker.to_string());
    }

    pub fn increment(&mut self, skipped: bool) {
        match skipped {
            true => self.skipped += 1,
            false => self.collected += 1,
        }
    }

    pub fn summary(&self) -> String {
        let duration = Local::now() - self.start_time;

        let time_elapsed = format!(
            "{}:{}:{}",
            duration.num_hours(),
            duration.num_minutes(),
            duration.num_seconds()
        );

        format!(
            "Finished in {time_elapsed}\n    * {} attempted proxies\n    * {} quotes collected\n    * {} quotes skipped",
            self.proxy_attempt, self.collected, self.skipped
        )
    }
}
