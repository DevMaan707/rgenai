pub mod embedding_client;
pub mod image_client;
pub mod text_client;

pub use embedding_client::VectorClient as EmbeddingClient;
pub use image_client::ImageClient;
pub use text_client::TextClient;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ModelProvider {
    Amazon,
    Anthropic,
    Cohere,
    AI21,
    Meta,
    Mistral,
}
