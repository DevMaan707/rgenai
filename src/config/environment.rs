use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub port: Option<u16>,
    pub aws_region: Option<String>,
    pub log_level: Option<String>,
    pub enable_streaming: bool,
    pub request_timeout_seconds: u64,
    pub max_concurrent_requests: usize,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            port: Some(8080),
            aws_region: None,
            log_level: Some("info".to_string()),
            enable_streaming: true,
            request_timeout_seconds: 30,
            max_concurrent_requests: 100,
        }
    }
}

impl Config {
    pub fn from_env() -> Self {
        Self {
            port: env::var("PORT").ok().and_then(|p| p.parse().ok()),
            aws_region: env::var("AWS_REGION").ok(),
            log_level: env::var("LOG_LEVEL").ok(),
            enable_streaming: env::var("ENABLE_STREAMING")
                .unwrap_or_default()
                .parse()
                .unwrap_or(true),
            request_timeout_seconds: env::var("REQUEST_TIMEOUT_SECONDS")
                .ok()
                .and_then(|t| t.parse().ok())
                .unwrap_or(30),
            max_concurrent_requests: env::var("MAX_CONCURRENT_REQUESTS")
                .ok()
                .and_then(|r| r.parse().ok())
                .unwrap_or(100),
        }
    }
}
