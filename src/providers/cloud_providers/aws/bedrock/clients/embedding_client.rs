use crate::{
    error::{BedrockError, Result},
    providers::cloud_providers::aws::bedrock::{models::EmbeddingRequest, ModelProvider},
};
use aws_sdk_bedrockruntime::{primitives::Blob, Client};
use serde_json::json;

#[derive(Clone)]
pub struct VectorClient {
    client: Client,
}

impl VectorClient {
    pub fn new(client: Client) -> Self {
        Self { client }
    }

    pub async fn generate_embedding(&self, request: EmbeddingRequest) -> Result<String> {
        let (model_id, request_payload) = self.build_request_payload(&request)?;

        let request_json = serde_json::to_string(&request_payload)
            .map_err(|e| BedrockError::SerializationError(e.to_string()))?;

        log::info!("Generating embedding with model: {}", model_id);
        log::debug!("Embedding request payload: {}", request_json);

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
        request: &EmbeddingRequest,
    ) -> Result<(String, serde_json::Value)> {
        let provider = request.provider.clone().unwrap_or(ModelProvider::Amazon);

        let (default_model, payload) = match provider {
            ModelProvider::Amazon => {
                let model_id = request
                    .model_id
                    .as_deref()
                    .unwrap_or("amazon.titan-embed-text-v1");
                let payload = json!({
                    "inputText": request.text
                });
                (model_id, payload)
            }
            ModelProvider::Cohere => {
                let model_id = request
                    .model_id
                    .as_deref()
                    .unwrap_or("cohere.embed-english-v3");
                let payload = json!({
                    "texts": [request.text],
                    "input_type": request.input_type.as_deref().unwrap_or("search_document"),
                });
                (model_id, payload)
            }
            ModelProvider::Anthropic
            | ModelProvider::AI21
            | ModelProvider::Meta
            | ModelProvider::Mistral => {
                return Err(BedrockError::RequestError(format!(
                    "{:?} doesn't support embeddings via Bedrock",
                    provider
                )));
            }
        };

        Ok((default_model.to_string(), payload))
    }
}
