use thiserror::Error;

#[derive(Error, Debug)]
pub enum StorageError {
    #[error("Storage error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Invalid or expired upload token")]
    InvalidToken,

    #[error("Object not found: {0}")]
    NotFound(String),

    #[error("Size mismatch: expected {expected} bytes, got {actual} bytes")]
    SizeMismatch { expected: i64, actual: i64 },

    #[error("Storage configuration error: {0}")]
    Config(String),
}
