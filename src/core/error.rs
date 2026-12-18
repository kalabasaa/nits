use std::error::Error;
use std::fmt;

/// Errors NITS can report to the user
#[derive(Debug)]
pub enum NitsError {
    /// Bad command input, like a malformed URL or unknown export format
    InvalidInput(String),
    /// Network inspection or monitoring failed
    Network(String),
    /// A request to a scan target failed
    Request(String),
    /// A scan report could not be read, found or exported
    Report(String),
}

impl fmt::Display for NitsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NitsError::InvalidInput(msg) => write!(f, "invalid input: {msg}"),
            NitsError::Network(msg) => write!(f, "network error: {msg}"),
            NitsError::Request(msg) => write!(f, "request failed: {msg}"),
            NitsError::Report(msg) => write!(f, "report error: {msg}"),
        }
    }
}

impl Error for NitsError {}

/// Shorthand so functions can return `Result<T>`
pub type Result<T> = std::result::Result<T, NitsError>;