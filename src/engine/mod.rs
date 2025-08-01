use crate::{
    context::{ConversationContext, Message, MessageRole},
    error::RgenResult,
    providers::{
        cloud_providers::aws::bedrock::BedrockClient,
        llm::{anthropic::AnthropicClient, openai::OpenAIClient},
    },
    traits::TextGenerator,
};
use async_trait::async_trait;
use std::sync::Arc;
use tokio::sync::RwLock;

#[derive(Debug, Clone)]
pub enum LLMProvider {
    OpenAI {
        client: OpenAIClient,
        model: String,
    },
    Anthropic {
        client: AnthropicClient,
        model: String,
    },
    Bedrock {
        client: BedrockClient,
        model: String,
    },
}

pub struct LLMEngine {
    current_provider: Arc<RwLock<LLMProvider>>,
    context: Arc<RwLock<ConversationContext>>,
    auto_context: bool,
}

impl LLMEngine {
    pub fn new(provider: LLMProvider) -> Self {
        Self {
            current_provider: Arc::new(RwLock::new(provider)),
            context: Arc::new(RwLock::new(ConversationContext::new())),
            auto_context: true,
        }
    }

    pub fn with_context_management(mut self, enabled: bool) -> Self {
        self.auto_context = enabled;
        self
    }

    pub async fn switch_provider(&self, new_provider: LLMProvider) {
        let mut provider = self.current_provider.write().await;
        *provider = new_provider;
    }

    pub async fn add_system_message(&self, content: &str) {
        if self.auto_context {
            let mut context = self.context.write().await;
            context.add_message(Message {
                role: MessageRole::System,
                content: content.to_string(),
                timestamp: chrono::Utc::now(),
                metadata: None,
            });
        }
    }

    pub async fn clear_context(&self) {
        let mut context = self.context.write().await;
        context.clear();
    }

    pub async fn generate_with_context(&self, prompt: &str) -> RgenResult<String> {
        if self.auto_context {
            {
                let mut context = self.context.write().await;
                context.add_message(Message {
                    role: MessageRole::User,
                    content: prompt.to_string(),
                    timestamp: chrono::Utc::now(),
                    metadata: None,
                });
            }

            let response = self.generate_with_full_context().await?;

            {
                let mut context = self.context.write().await;
                context.add_message(Message {
                    role: MessageRole::Assistant,
                    content: response.clone(),
                    timestamp: chrono::Utc::now(),
                    metadata: None,
                });
            }

            Ok(response)
        } else {
            self.generate_single(prompt).await
        }
    }

    async fn generate_with_full_context(&self) -> RgenResult<String> {
        let provider = self.current_provider.read().await;
        let context = self.context.read().await;

        let messages = context.get_context_for_provider(&self.get_provider_name(&provider));
        let formatted_prompt = self
            .format_messages_for_provider(&provider, &messages)
            .await?;

        match &*provider {
            LLMProvider::OpenAI { client, model } => {
                client.generate_with_messages(&messages, model).await
            }
            LLMProvider::Anthropic { client, model } => {
                client.generate_with_messages(&messages, model).await
            }
            LLMProvider::Bedrock { client, model } => {
                client.text().generate(crate::providers::cloud_providers::aws::bedrock::models::TextGenerationRequest {
                    prompt: formatted_prompt,
                    model_id: Some(model.clone()),
                    max_tokens: Some(1000),
                    temperature: Some(0.7),
                    stream: Some(false),
                    provider: None,
                }).await
            }
        }
    }

    async fn generate_single(&self, prompt: &str) -> RgenResult<String> {
        let provider = self.current_provider.read().await;

        match &*provider {
            LLMProvider::OpenAI { client, model } => {
                client.generate(prompt).await
            }
            LLMProvider::Anthropic { client, model } => {
                client.generate(prompt).await
            }
            LLMProvider::Bedrock { client, model } => {
                client.text().generate(crate::providers::cloud_providers::aws::bedrock::models::TextGenerationRequest {
                    prompt: prompt.to_string(),
                    model_id: Some(model.clone()),
                    max_tokens: Some(1000),
                    temperature: Some(0.7),
                    stream: Some(false),
                    provider: None,
                }).await
            }
        }
    }

    fn get_provider_name(&self, provider: &LLMProvider) -> String {
        match provider {
            LLMProvider::OpenAI { .. } => "openai".to_string(),
            LLMProvider::Anthropic { .. } => "anthropic".to_string(),
            LLMProvider::Bedrock { .. } => "bedrock".to_string(),
        }
    }

    async fn format_messages_for_provider(
        &self,
        provider: &LLMProvider,
        messages: &[Message],
    ) -> RgenResult<String> {
        match provider {
            LLMProvider::Bedrock { .. } => {
                let mut formatted = String::new();
                for message in messages {
                    match message.role {
                        MessageRole::System => {
                            formatted.push_str(&format!("System: {}\n", message.content))
                        }
                        MessageRole::User => {
                            formatted.push_str(&format!("Human: {}\n", message.content))
                        }
                        MessageRole::Assistant => {
                            formatted.push_str(&format!("Assistant: {}\n", message.content))
                        }
                        MessageRole::Tool => {
                            formatted.push_str(&format!("Tool: {}\n", message.content))
                        }
                    }
                }
                formatted.push_str("Assistant: ");
                Ok(formatted)
            }
            _ => Ok(String::new()),
        }
    }
}

#[async_trait]
impl TextGenerator for LLMEngine {
    async fn generate(&self, prompt: &str) -> RgenResult<String> {
        self.generate_with_context(prompt).await
    }

    async fn generate_stream(
        &self,
        prompt: &str,
    ) -> RgenResult<Box<dyn futures::Stream<Item = RgenResult<String>> + Send + Unpin>> {
        todo!("Implement streaming with context management")
    }
}
