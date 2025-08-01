use rgenai::{BedrockClient, BedrockConfig, EmbeddingRequest, ModelProvider};
use std::env;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    rgenai::logger::init()?;

    let access_key = env::var("AWS_ACCESS_KEY_ID")?;
    let secret_key = env::var("AWS_SECRET_ACCESS_KEY")?;
    let region = env::var("AWS_REGION").unwrap_or_else(|_| "us-east-1".to_string());

    let config = BedrockConfig::new()
        .with_region(&region)
        .with_credentials(access_key, secret_key);

    let client = BedrockClient::new(config).await?;

    let titan_request = EmbeddingRequest {
        text: "Hello, this is a test sentence for embedding generation.".to_string(),
        provider: Some(ModelProvider::Amazon),
        model_id: None,
        input_type: None,
    };

    let titan_response = client.vector().generate_embedding(titan_request).await?;
    println!("Titan embedding response: {}", titan_response);
    let cohere_request = EmbeddingRequest {
        text: "This is another test for Cohere embeddings.".to_string(),
        provider: Some(ModelProvider::Cohere),
        model_id: Some("cohere.embed-english-v3".to_string()),
        input_type: Some("search_document".to_string()),
    };

    let cohere_response = client.vector().generate_embedding(cohere_request).await?;
    println!("Cohere embedding response: {}", cohere_response);

    Ok(())
}
