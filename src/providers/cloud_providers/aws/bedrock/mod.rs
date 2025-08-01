pub mod clients;
pub mod models;

pub use clients::*;
pub use models::*;

// Keep the existing BedrockClient struct and implementation
use crate::config::provider_config::BedrockConfig;
use crate::error::provider_errors::Result;
use aws_sdk_bedrockruntime::Client;

#[derive(Clone)]
pub struct BedrockClient {
    text_client: TextClient,
    image_client: ImageClient,
    vector_client: EmbeddingClient,
}

impl BedrockClient {
    pub async fn new(bedrock_config: BedrockConfig) -> Result<Self> {
        // Keep existing implementation
        let aws_config = if let (Some(access_key), Some(secret_key)) =
            (&bedrock_config.access_key, &bedrock_config.secret_key)
        {
            aws_config::from_env()
                .credentials_provider(aws_sdk_bedrockruntime::config::Credentials::new(
                    access_key,
                    secret_key,
                    None,
                    None,
                    "bedrock-client",
                ))
                .region(aws_sdk_bedrockruntime::config::Region::new(
                    bedrock_config
                        .region
                        .unwrap_or_else(|| "us-east-1".to_string()),
                ))
                .load()
                .await
        } else {
            aws_config::load_from_env().await
        };

        let client = Client::new(&aws_config);

        Ok(Self {
            text_client: TextClient::new(client.clone()),
            image_client: ImageClient::new(client.clone()),
            vector_client: EmbeddingClient::new(client.clone()),
        })
    }

    pub fn text(&self) -> &TextClient {
        &self.text_client
    }

    pub fn image(&self) -> &ImageClient {
        &self.image_client
    }

    pub fn vector(&self) -> &EmbeddingClient {
        &self.vector_client
    }
}
