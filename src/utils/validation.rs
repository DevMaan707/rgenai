use crate::error::{RgenError, RgenResult, ValidationError};

pub fn validate_prompt(prompt: &str) -> RgenResult<()> {
    if prompt.is_empty() {
        return Err(RgenError::Validation(ValidationError::RequiredField(
            "prompt".to_string(),
        )));
    }

    if prompt.len() > 100000 {
        return Err(RgenError::Validation(ValidationError::InvalidLength(
            "prompt".to_string(),
            1,
            100000,
        )));
    }

    Ok(())
}

pub fn validate_max_tokens(max_tokens: Option<i32>) -> RgenResult<()> {
    if let Some(tokens) = max_tokens {
        if tokens <= 0 || tokens > 8192 {
            return Err(RgenError::Validation(ValidationError::OutOfRange(
                "max_tokens must be between 1 and 8192".to_string(),
            )));
        }
    }
    Ok(())
}

pub fn validate_temperature(temperature: Option<f32>) -> RgenResult<()> {
    if let Some(temp) = temperature {
        if temp < 0.0 || temp > 2.0 {
            return Err(RgenError::Validation(ValidationError::OutOfRange(
                "temperature must be between 0.0 and 2.0".to_string(),
            )));
        }
    }
    Ok(())
}

pub fn validate_image_dimensions(width: Option<u32>, height: Option<u32>) -> RgenResult<()> {
    if let Some(w) = width {
        if w < 64 || w > 2048 {
            return Err(RgenError::Validation(ValidationError::OutOfRange(
                "width must be between 64 and 2048".to_string(),
            )));
        }
    }

    if let Some(h) = height {
        if h < 64 || h > 2048 {
            return Err(RgenError::Validation(ValidationError::OutOfRange(
                "height must be between 64 and 2048".to_string(),
            )));
        }
    }

    Ok(())
}
