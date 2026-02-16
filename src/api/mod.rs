pub mod efetch;
pub mod esearch;
pub mod esummary;

use crate::error::PubmedError;
use reqwest::Client;
use std::time::{Duration, Instant};
use tokio::time::sleep;

const BASE_URL: &str = "https://eutils.ncbi.nlm.nih.gov/entrez/eutils";
const TOOL_NAME: &str = "pubmed-cli";

pub struct NcbiClient {
    client: Client,
    email: Option<String>,
    api_key: Option<String>,
    last_request: std::sync::Mutex<Option<Instant>>,
}

impl NcbiClient {
    pub fn new(email: Option<String>, api_key: Option<String>) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .expect("Failed to build HTTP client");

        Self {
            client,
            email,
            api_key,
            last_request: std::sync::Mutex::new(None),
        }
    }

    fn min_interval(&self) -> Duration {
        if self.api_key.is_some() {
            Duration::from_millis(100) // 10 req/sec
        } else {
            Duration::from_millis(334) // 3 req/sec
        }
    }

    async fn rate_limit(&self) {
        let min_interval = self.min_interval();
        let wait = {
            let mut last = self.last_request.lock().unwrap();
            let now = Instant::now();
            match *last {
                Some(t) => {
                    let elapsed = now.duration_since(t);
                    if elapsed < min_interval {
                        // Reserve our slot by advancing the timestamp now
                        *last = Some(t + min_interval);
                        Some(min_interval - elapsed)
                    } else {
                        *last = Some(now);
                        None
                    }
                }
                None => {
                    *last = Some(now);
                    None
                }
            }
        };
        if let Some(wait) = wait {
            sleep(wait).await;
        }
    }

    fn base_params(&self) -> Vec<(&str, String)> {
        let mut params: Vec<(&str, String)> = vec![("tool", TOOL_NAME.to_string())];
        if let Some(ref email) = self.email {
            params.push(("email", email.clone()));
        }
        if let Some(ref key) = self.api_key {
            params.push(("api_key", key.clone()));
        }
        params
    }

    async fn get_with_retry(
        &self,
        url: &str,
        params: &[(&str, String)],
    ) -> Result<String, PubmedError> {
        let mut rate_limit_retries = 0u32;
        let mut server_error_retries = 0u32;

        loop {
            self.rate_limit().await;

            let response = self.client.get(url).query(params).send().await?;
            let status = response.status();

            if status.is_success() {
                return Ok(response.text().await?);
            }

            if status.as_u16() == 429 && rate_limit_retries < 3 {
                rate_limit_retries += 1;
                eprintln!("Rate limited, retrying in 1s ({}/3)", rate_limit_retries);
                sleep(Duration::from_secs(1)).await;
                continue;
            }

            if status.is_server_error() && server_error_retries < 1 {
                server_error_retries += 1;
                eprintln!("Server error {}, retrying in 2s", status);
                sleep(Duration::from_secs(2)).await;
                continue;
            }

            if status.as_u16() == 429 {
                return Err(PubmedError::RateLimited);
            }

            return Err(PubmedError::Api(format!(
                "NCBI API returned status {}",
                status
            )));
        }
    }
}
