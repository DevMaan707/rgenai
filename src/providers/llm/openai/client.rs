use crate::{
    config::provider_config::OpenAIConfig, context::Message, error::RgenResult,
    traits::TextGenerator,
};
use async_trait::async_trait;
use reqwest::Client;
use serde_json::json;

pub struct OpenAIClient {
    client: Client,
    config: OpenAIConfig,
}

impl OpenAIClient {
    pub fn new(config: OpenAIConfig) -> Self {
        Self {
            client: Client::new(),
            config,
        }
    }

    pub async fn generate_with_messages(
        &self,
        messages: &[Message],
        model: &str,
    ) -> RgenResult<String> {
        let messages_json: Vec<serde_json::Value> = messages
            .iter()
            .map(|msg| {
                json!({
                    "role": match msg.role {
                        crate::context::MessageRole::System => "system",
                        crate::context::MessageRole::User => "user",
                        crate::context::MessageRole::Assistant => "assistant",
                        crate::context::MessageRole::Tool => "tool",
                    },
                    "content": msg.content
                })
            })
            .collect();

        let payload = json!({
            "model": model,
            "messages": messages_json,
            "max_tokens": 1000,
            "temperature": 0.7
        });

        // Make API call to OpenAI
        // Implementation details...
        todo!("Implement OpenAI API call")
    }
}

#[async_trait]
impl TextGenerator for OpenAIClient {
    async fn generate(&self, prompt: &str) -> RgenResult<String> {
        let messages = vec![Message {
            role: crate::context::MessageRole::User,
            content: prompt.to_string(),
            timestamp: chrono::Utc::now(),
            metadata: None,
        }];
        self.generate_with_messages(&messages, "gpt-4").await
    }

    async fn generate_stream(
        &self,
        _prompt: &str,
    ) -> RgenResult<Box<dyn futures::Stream<Item = RgenResult<String>> + Send + Unpin>> {
        todo!("Implement OpenAI streaming")
    }
}
