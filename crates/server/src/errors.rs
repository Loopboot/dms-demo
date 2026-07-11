use auth::errors::PasswordErrors;
use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use database::errors::DatabaseError;
use serde_json::json;
use storage::StorageError;

#[derive(thiserror::Error, Debug)]
pub enum AppError {
    #[error("Authentication failed")]
    Unauthorized,

    #[error("Account is pending activation")]
    PendingActivation,

    #[error("Permission denied")]
    Forbidden,

    #[error("{0}")]
    Validation(String),

    #[error("{0}")]
    Conflict(String),

    #[error("{0} not found")]
    NotFound(String),

    #[error("Database error occurred")]
    Database(DatabaseError),

    #[error("Internal JWT error")]
    Jwt(#[from] jsonwebtoken::errors::Error),

    #[error(transparent)]
    Password(#[from] PasswordErrors),

    #[error("Storage error occurred")]
    Storage(StorageError),
}

impl From<DatabaseError> for AppError {
    fn from(error: DatabaseError) -> Self {
        match error {
            DatabaseError::UserNotFound => Self::NotFound("User".to_owned()),
            DatabaseError::DuplicateUser => {
                Self::Conflict("An account with this email already exists".to_owned())
            }
            DatabaseError::DocumentNotFound => Self::NotFound("Document".to_owned()),
            DatabaseError::InvalidDocumentState => {
                Self::Validation("Document is not in a valid state for this operation".to_owned())
            }
            error => Self::Database(error),
        }
    }
}

impl From<StorageError> for AppError {
    fn from(error: StorageError) -> Self {
        match error {
            StorageError::NotFound(msg) => Self::NotFound(msg),
            StorageError::InvalidToken => Self::Unauthorized,
            StorageError::SizeMismatch { expected, actual } => Self::Validation(format!(
                "Upload size mismatch: expected {expected} bytes, got {actual} bytes"
            )),
            error => {
                tracing::error!(error = ?error, "storage operation failed");
                Self::Storage(error)
            }
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            Self::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                "Invalid credentials or token".to_owned(),
            ),
            Self::PendingActivation => (
                StatusCode::FORBIDDEN,
                "Your account is pending administrator activation".to_owned(),
            ),
            Self::Forbidden => (StatusCode::FORBIDDEN, "Permission denied".to_owned()),
            Self::Validation(message) => (StatusCode::BAD_REQUEST, message),
            Self::Conflict(message) => (StatusCode::CONFLICT, message),
            Self::NotFound(resource) => (StatusCode::NOT_FOUND, format!("{resource} not found")),
            Self::Database(error) => {
                tracing::error!(error = ?error, "database operation failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "An internal database error occurred".to_owned(),
                )
            }
            Self::Jwt(error) => {
                tracing::debug!(error = ?error, "token validation failed");
                (
                    StatusCode::UNAUTHORIZED,
                    "Invalid or expired token".to_owned(),
                )
            }
            Self::Password(PasswordErrors::PasswordMismatch) => (
                StatusCode::UNAUTHORIZED,
                "Invalid credentials or token".to_owned(),
            ),
            Self::Password(PasswordErrors::Argon2(error)) => {
                tracing::error!(error, "password hashing failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "An internal error occurred".to_owned(),
                )
            }
            Self::Storage(error) => {
                tracing::error!(error = ?error, "storage operation failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "A storage error occurred".to_owned(),
                )
            }
        };

        (
            status,
            Json(json!({
                "success": false,
                "error": message,
            })),
        )
            .into_response()
    }
}
