use rgenai::{BedrockClient, BedrockConfig, ImageGenerationRequest, ModelProvider};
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

    let request = ImageGenerationRequest {
        prompt: "A beautiful sunset over mountains, digital art style".to_string(),
        provider: Some(ModelProvider::Amazon),
        model_id: None,
        width: Some(1024),
        height: Some(1024),
        num_images: Some(1),
        quality: Some("standard".to_string()),
        cfg_scale: Some(8.0),
    };

    let response = client.image().generate(request).await?;
    println!("Image generation response: {}", response);

    Ok(())
}
