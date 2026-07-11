use crate::{AuthService, errors::PasswordErrors};
use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
};

use rand_core::OsRng;
impl AuthService {
    pub fn hash_password(password: &str) -> Result<String, PasswordErrors> {
        let salt = SaltString::generate(&mut OsRng);
        Ok(Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map_err(|e| PasswordErrors::Argon2(e.to_string()))?
            .to_string())
    }

    pub fn verify_password(password: &str, hash: &str) -> Result<(), PasswordErrors> {
        let parsed_hash =
            PasswordHash::new(hash).map_err(|e| PasswordErrors::Argon2(e.to_string()))?;
        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &parsed_hash)
            .map_err(|_| PasswordErrors::PasswordMismatch))?
    }
}
