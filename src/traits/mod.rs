use crate::error::RgenResult;
use async_trait::async_trait;

#[async_trait]
pub trait TextGenerator {
    async fn generate(&self, prompt: &str) -> RgenResult<String>;
    async fn generate_stream(
        &self,
        prompt: &str,
    ) -> RgenResult<Box<dyn futures::Stream<Item = RgenResult<String>> + Send + Unpin>>;
}

#[async_trait]
pub trait ImageGenerator {
    async fn generate(&self, prompt: &str) -> RgenResult<Vec<String>>;
}

#[async_trait]
pub trait EmbeddingGenerator {
    async fn generate(&self, text: &str) -> RgenResult<Vec<f32>>;
    async fn generate_batch(&self, texts: Vec<String>) -> RgenResult<Vec<Vec<f32>>>;
}

#[async_trait]
pub trait VectorStore {
    async fn insert(
        &self,
        vectors: Vec<crate::models::storage::VectorInsert>,
    ) -> RgenResult<Vec<crate::models::storage::InsertResult>>;
    async fn search(
        &self,
        query: crate::models::storage::VectorSearch,
    ) -> RgenResult<crate::models::storage::VectorSearchResponse>;
    async fn delete(
        &self,
        ids: Vec<String>,
    ) -> RgenResult<Vec<crate::models::storage::DeleteResult>>;
}
