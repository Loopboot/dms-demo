use thiserror::Error;

#[derive(Error, Debug)]
pub enum DatabaseError {
    #[error("Database error: {0}")]
    Sqlx(#[from] sqlx::Error),

    #[error("User not found")]
    UserNotFound,

    #[error("A user with this email already exists")]
    DuplicateUser,

    #[error("Document not found")]
    DocumentNotFound,

    #[error("Document is not in a valid state for this operation")]
    InvalidDocumentState,
}
