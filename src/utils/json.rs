use crate::error::{RgenError, RgenResult, ValidationError};
use serde::{Deserialize, Serialize};

pub fn serialize_json<T: Serialize>(data: &T) -> RgenResult<String> {
    serde_json::to_string(data)
        .map_err(|e| RgenError::Validation(ValidationError::InvalidFormat(e.to_string())))
}

pub fn deserialize_json<T: for<'de> Deserialize<'de>>(json: &str) -> RgenResult<T> {
    serde_json::from_str(json)
        .map_err(|e| RgenError::Validation(ValidationError::InvalidFormat(e.to_string())))
}

pub fn pretty_print_json<T: Serialize>(data: &T) -> RgenResult<String> {
    serde_json::to_string_pretty(data)
        .map_err(|e| RgenError::Validation(ValidationError::InvalidFormat(e.to_string())))
}
