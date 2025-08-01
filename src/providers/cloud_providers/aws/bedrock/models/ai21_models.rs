use serde::{Deserialize, Serialize};

use crate::providers::cloud_providers::aws::bedrock::ModelProvider;

#[derive(Debug, Clone, Deserialize)]
pub struct EmbeddingRequest {
    pub text: String,
    pub model_id: Option<String>,
    pub provider: Option<ModelProvider>,
    pub input_type: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct EmbeddingResponse {
    pub embedding: Vec<f32>,
    pub model: String,
    pub dimensions: usize,
}

#[derive(Serialize, Deserialize)]
pub struct TitanEmbeddingResponse {
    pub embedding: Vec<f32>,
}

#[derive(Serialize, Deserialize)]
pub struct CohereEmbeddingRequest {
    pub texts: Vec<String>,
    pub input_type: String,
}

#[derive(Serialize, Deserialize)]
pub struct CohereEmbeddingResponse {
    pub embeddings: Vec<Vec<f32>>,
}
