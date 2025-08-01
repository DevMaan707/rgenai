use serde::{Deserialize, Serialize};
use std::collections::VecDeque;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub role: MessageRole,
    pub content: String,
    pub timestamp: chrono::DateTime<chrono::Utc>,
    pub metadata: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MessageRole {
    System,
    User,
    Assistant,
    Tool,
}

#[derive(Debug, Clone)]
pub struct ConversationContext {
    pub id: String,
    pub messages: VecDeque<Message>,
    pub max_messages: usize,
    pub max_tokens: usize,
    pub current_tokens: usize,
}

impl ConversationContext {
    pub fn new() -> Self {
        Self {
            id: Uuid::new_v4().to_string(),
            messages: VecDeque::new(),
            max_messages: 50,
            max_tokens: 8000,
            current_tokens: 0,
        }
    }

    pub fn add_message(&mut self, message: Message) {
        let estimated_tokens = message.content.len() / 4;
        self.current_tokens += estimated_tokens;

        self.messages.push_back(message);
        while self.messages.len() > self.max_messages || self.current_tokens > self.max_tokens {
            if let Some(removed) = self.messages.pop_front() {
                self.current_tokens -= removed.content.len() / 4;
            }
        }
    }

    pub fn get_context_for_provider(&self, provider: &str) -> Vec<Message> {
        match provider {
            "anthropic" | "openai" => self.messages.iter().cloned().collect(),
            "bedrock" => self.messages.iter().cloned().collect(),
            _ => self.messages.iter().cloned().collect(),
        }
    }

    pub fn clear(&mut self) {
        self.messages.clear();
        self.current_tokens = 0;
    }
}
