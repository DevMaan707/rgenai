use std::fmt;

#[derive(Debug)]
pub enum NetworkError {
    ConnectionTimeout,
    ConnectionRefused,
    DnsResolution(String),
    HttpError(u16, String),
    TlsError(String),
    RequestTimeout,
    InvalidUrl(String),
}

impl fmt::Display for NetworkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NetworkError::ConnectionTimeout => write!(f, "Connection timeout"),
            NetworkError::ConnectionRefused => write!(f, "Connection refused"),
            NetworkError::DnsResolution(msg) => write!(f, "DNS resolution error: {}", msg),
            NetworkError::HttpError(code, msg) => write!(f, "HTTP {} error: {}", code, msg),
            NetworkError::TlsError(msg) => write!(f, "TLS error: {}", msg),
            NetworkError::RequestTimeout => write!(f, "Request timeout"),
            NetworkError::InvalidUrl(url) => write!(f, "Invalid URL: {}", url),
        }
    }
}

impl std::error::Error for NetworkError {}
