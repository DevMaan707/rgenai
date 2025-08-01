use super::{LLMEngine, LLMProvider};
use crate::{
    config::{provider_config::*, SecretsConfig},
    error::RgenResult,
    providers::{
        cloud_providers::aws::bedrock::BedrockClient,
        llm::{anthropic::AnthropicClient, openai::OpenAIClient},
    },
};

pub struct LLMEngineBuilder {
    secrets: Option<SecretsConfig>,
    auto_context: bool,
    max_context_messages: Option<usize>,
    max_context_tokens: Option<usize>,
}

impl LLMEngineBuilder {
    pub fn new() -> Self {
        Self {
            secrets: None,
            auto_context: true,
            max_context_messages: None,
            max_context_tokens: None,
        }
    }

    pub fn with_secrets(mut self, secrets: SecretsConfig) -> Self {
        self.secrets = Some(secrets);
        self
    }

    pub fn with_context_management(mut self, enabled: bool) -> Self {
        self.auto_context = enabled;
        self
    }

    pub fn with_context_limits(mut self, max_messages: usize, max_tokens: usize) -> Self {
        self.max_context_messages = Some(max_messages);
        self.max_context_tokens = Some(max_tokens);
        self
    }

    pub async fn build_openai(self, model: &str) -> RgenResult<LLMEngine> {
        let config = if let Some(secrets) = &self.secrets {
            OpenAIConfig {
                api_key: secrets.openai_api_key.clone(),
                ..Default::default()
            }
        } else {
            OpenAIConfig::from_env()
        };

        let client = OpenAIClient::new(config);
        let provider = LLMProvider::OpenAI {
            client,
            model: model.to_string(),
        };

        let mut engine = LLMEngine::new(provider).with_context_management(self.auto_context);

        if let (Some(max_messages), Some(max_tokens)) =
            (self.max_context_messages, self.max_context_tokens)
        {
            engine.context.write().await.max_messages = max_messages;
            engine.context.write().await.max_tokens = max_tokens;
        }

        Ok(engine)
    }

    pub async fn build_anthropic(self, model: &str) -> RgenResult<LLMEngine> {
        let config = if let Some(secrets) = &self.secrets {
            AnthropicConfig {
                api_key: secrets.anthropic_api_key.clone(),
                ..Default::default()
            }
        } else {
            AnthropicConfig::from_env()
        };

        let client = AnthropicClient::new(config);
        let provider = LLMProvider::Anthropic {
            client,
            model: model.to_string(),
        };

        let mut engine = LLMEngine::new(provider).with_context_management(self.auto_context);

        if let (Some(max_messages), Some(max_tokens)) =
            (self.max_context_messages, self.max_context_tokens)
        {
            engine.context.write().await.max_messages = max_messages;
            engine.context.write().await.max_tokens = max_tokens;
        }

        Ok(engine)
    }

    pub async fn build_bedrock(self, model: &str, region: Option<String>) -> RgenResult<LLMEngine> {
        let config = if let Some(secrets) = &self.secrets {
            BedrockConfig {
                region,
                access_key: secrets.aws_access_key.clone(),
                secret_key: secrets.aws_secret_key.clone(),
            }
        } else {
            BedrockConfig::from_env()
        };

        let client = BedrockClient::new(config).await?;
        let provider = LLMProvider::Bedrock {
            client,
            model: model.to_string(),
        };

        let mut engine = LLMEngine::new(provider).with_context_management(self.auto_context);

        if let (Some(max_messages), Some(max_tokens)) =
            (self.max_context_messages, self.max_context_tokens)
        {
            engine.context.write().await.max_messages = max_messages;
            engine.context.write().await.max_tokens = max_tokens;
        }

        Ok(engine)
    }
}
