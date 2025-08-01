use crate::{
    error::{BedrockError, Result},
    providers::cloud_providers::aws::bedrock::{models::ImageGenerationRequest, ModelProvider},
};
use aws_sdk_bedrockruntime::{primitives::Blob, Client};
use serde_json::json;

#[derive(Clone)]
pub struct ImageClient {
    client: Client,
}

impl ImageClient {
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    pub async fn generate(&self, request: ImageGenerationRequest) -> Result<String> {
        let (model_id, request_payload) = self.build_request_payload(&request)?;

        let request_json = serde_json::to_string(&request_payload)
            .map_err(|e| BedrockError::SerializationError(e.to_string()))?;

        log::info!("Generating image with model: {}", model_id);
        log::debug!("Image request payload: {}", request_json);

        let response = self
            .client
            .invoke_model()
            .model_id(&model_id)
            .content_type("application/json")
            .accept("application/json")
            .body(Blob::new(request_json.into_bytes()))
            .send()
            .await
            .map_err(|e| BedrockError::AwsError(e.to_string()))?;

        let response_bytes = response.body.into_inner();
        String::from_utf8(response_bytes).map_err(|e| BedrockError::ResponseError(e.to_string()))
    }

    fn build_request_payload(
        &self,
        request: &ImageGenerationRequest,
    ) -> Result<(String, serde_json::Value)> {
        let provider = request.provider.clone().unwrap_or(ModelProvider::Amazon);

        let (default_model, payload) = match provider {
            ModelProvider::Amazon => {
                let model_id = request
                    .model_id
                    .as_deref()
                    .unwrap_or("amazon.titan-image-generator-v1");
                let payload = json!({
                    "taskType": "TEXT_IMAGE",
                    "textToImageParams": {
                        "text": request.prompt,
                        "width": request.width.unwrap_or(1024),
                        "height": request.height.unwrap_or(1024)
                    },
                    "imageGenerationConfig": {
                        "numberOfImages": request.num_images.unwrap_or(1),
                        "quality": request.quality.as_deref().unwrap_or("standard"),
                        "cfgScale": request.cfg_scale.unwrap_or(8.0)
                    }
                });
                (model_id, payload)
            }
            ModelProvider::Anthropic => {
                return Err(BedrockError::RequestError(
                    "Anthropic doesn't support image generation via Bedrock".into(),
                ));
            }
            ModelProvider::AI21 => {
                let model_id = request.model_id.as_deref().unwrap_or("ai21.j2-ultra-v1");
                let payload = json!({
                    "prompt": request.prompt,
                    "width": request.width.unwrap_or(1024),
                    "height": request.height.unwrap_or(1024),
                    "numImages": request.num_images.unwrap_or(1)
                });
                (model_id, payload)
            }
            ModelProvider::Meta => {
                return Err(BedrockError::RequestError(
                    "Meta doesn't support image generation via Bedrock".into(),
                ));
            }
            ModelProvider::Cohere => {
                return Err(BedrockError::RequestError(
                    "Cohere doesn't support image generation via Bedrock".into(),
                ));
            }
            ModelProvider::Mistral => {
                return Err(BedrockError::RequestError(
                    "Mistral doesn't support image generation via Bedrock".into(),
                ));
            }
        };

        Ok((default_model.to_string(), payload))
    }
}
