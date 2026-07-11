use thiserror::Error;

#[derive(Error, Debug)]
pub enum PasswordErrors {
    #[error("Password do not match")]
    PasswordMismatch,

    #[error("Hashing failed: {0}")]
    Argon2(String),
}
