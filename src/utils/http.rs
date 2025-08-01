use crate::error::{NetworkError, RgenError, RgenResult};
use reqwest::{Client, Response};
use std::time::Duration;

pub struct HttpClient {
    client: Client,
    timeout: Duration,
}

impl HttpClient {
    pub fn new() -> Self {
        Self {
            client: Client::new(),
            timeout: Duration::from_secs(30),
        }
    }

    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    pub async fn get(&self, url: &str) -> RgenResult<Response> {
        self.client
            .get(url)
            .timeout(self.timeout)
            .send()
            .await
            .map_err(|e| RgenError::Network(NetworkError::HttpError(0, e.to_string())))
    }

    pub async fn post(&self, url: &str, body: &str) -> RgenResult<Response> {
        self.client
            .post(url)
            .timeout(self.timeout)
            .header("Content-Type", "application/json")
            .body(body.to_string())
            .send()
            .await
            .map_err(|e| RgenError::Network(NetworkError::HttpError(0, e.to_string())))
    }
}

impl Default for HttpClient {
    fn default() -> Self {
        Self::new()
    }
}
