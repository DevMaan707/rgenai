pub mod network_errors;
pub mod provider_errors;
pub mod validation_errors;

pub use network_errors::NetworkError;
pub use provider_errors::*;
pub use validation_errors::ValidationError;

// Unified error type
#[derive(Debug)]
pub enum RgenError {
    Provider(BedrockError),
    Network(NetworkError),
    Validation(ValidationError),
    Internal(String),
}

impl std::fmt::Display for RgenError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RgenError::Provider(e) => write!(f, "Provider error: {}", e),
            RgenError::Network(e) => write!(f, "Network error: {}", e),
            RgenError::Validation(e) => write!(f, "Validation error: {}", e),
            RgenError::Internal(msg) => write!(f, "Internal error: {}", msg),
        }
    }
}

impl std::error::Error for RgenError {}

pub type RgenResult<T> = std::result::Result<T, RgenError>;
