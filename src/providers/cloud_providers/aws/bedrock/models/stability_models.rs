use crate::providers::cloud_providers::aws::bedrock::ModelProvider;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
pub struct StabilityImageRequest {
    pub prompt: String,
    pub model_id: Option<String>,
    pub provider: Option<ModelProvider>,
    pub width: Option<u32>,
    pub height: Option<u32>,
    pub steps: Option<u32>,
    pub cfg_scale: Option<f32>,
    pub seed: Option<u64>,
}

#[derive(Debug, Serialize)]
pub struct StabilityImageResponse {
    pub images: Vec<String>,
    pub model: String,
    pub seed: u64,
}
