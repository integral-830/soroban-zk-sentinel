use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    InputTooLarge { limit: usize, actual: usize },
    Json(String),
    UnsupportedSchemaVersion { expected: String, found: String },
    InvalidCheckRecord(String),
    InvalidFixture(String),
    InvalidTarget(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::InputTooLarge { limit, actual } => {
                write!(
                    f,
                    "input of {actual} bytes exceeds the limit of {limit} bytes"
                )
            }
            Error::Json(message) => write!(f, "invalid JSON: {message}"),
            Error::UnsupportedSchemaVersion { expected, found } => {
                write!(f, "unsupported schema version {found}, expected {expected}")
            }
            Error::InvalidCheckRecord(message) => write!(f, "invalid check record: {message}"),
            Error::InvalidFixture(message) => write!(f, "invalid fixture: {message}"),
            Error::InvalidTarget(message) => write!(f, "invalid target: {message}"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;
