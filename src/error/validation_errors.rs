use std::fmt;

#[derive(Debug)]
pub enum ValidationError {
    RequiredField(String),
    InvalidFormat(String),
    OutOfRange(String),
    InvalidLength(String, usize, usize),
    InvalidValue(String),
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValidationError::RequiredField(field) => write!(f, "Required field missing: {}", field),
            ValidationError::InvalidFormat(msg) => write!(f, "Invalid format: {}", msg),
            ValidationError::OutOfRange(msg) => write!(f, "Value out of range: {}", msg),
            ValidationError::InvalidLength(field, min, max) => {
                write!(
                    f,
                    "Invalid length for {}: must be between {} and {}",
                    field, min, max
                )
            }
            ValidationError::InvalidValue(msg) => write!(f, "Invalid value: {}", msg),
        }
    }
}

impl std::error::Error for ValidationError {}
