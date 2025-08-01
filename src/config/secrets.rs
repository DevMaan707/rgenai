use serde::{Deserialize, Serialize};
use std::env;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SecretsConfig {
    pub aws_access_key: Option<String>,
    pub aws_secret_key: Option<String>,
    pub openai_api_key: Option<String>,
    pub anthropic_api_key: Option<String>,
    pub cohere_api_key: Option<String>,
    pub together_api_key: Option<String>,
    pub fireworks_api_key: Option<String>,
}

impl Default for SecretsConfig {
    fn default() -> Self {
        Self {
            aws_access_key: None,
            aws_secret_key: None,
            openai_api_key: None,
            anthropic_api_key: None,
            cohere_api_key: None,
            together_api_key: None,
            fireworks_api_key: None,
        }
    }
}

impl SecretsConfig {
    pub fn from_env() -> Self {
        Self {
            aws_access_key: env::var("AWS_ACCESS_KEY_ID").ok(),
            aws_secret_key: env::var("AWS_SECRET_ACCESS_KEY").ok(),
            openai_api_key: env::var("OPENAI_API_KEY").ok(),
            anthropic_api_key: env::var("ANTHROPIC_API_KEY").ok(),
            cohere_api_key: env::var("COHERE_API_KEY").ok(),
            together_api_key: env::var("TOGETHER_API_KEY").ok(),
            fireworks_api_key: env::var("FIREWORKS_API_KEY").ok(),
        }
    }
}
