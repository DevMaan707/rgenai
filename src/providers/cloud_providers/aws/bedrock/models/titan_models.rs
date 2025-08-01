use serde::{Deserialize, Serialize};

use crate::providers::cloud_providers::aws::bedrock::ModelProvider;

#[derive(Debug, Clone, Deserialize)]
pub struct ImageGenerationRequest {
    pub prompt: String,
    pub model_id: Option<String>,
    pub provider: Option<ModelProvider>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub num_images: Option<u32>,
    pub quality: Option<String>,
    pub cfg_scale: Option<f32>,
}

#[derive(Debug, Serialize)]
pub struct ImageGenerationResponse {
    pub images: Vec<String>,
    pub model: String,
    pub seed: Option<u64>,
}
