use std::{collections::HashMap, path::PathBuf};

use async_trait::async_trait;
use base64::Engine;
use serde::{Deserialize, Serialize};

use crate::{Storage, StorageError, UploadTarget};

#[derive(Debug, Clone)]
pub struct LocalStore {
    base_path: PathBuf,
    base_url: String,
    secret: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct UploadClaims {
    key: String,
    exp: usize,
}

impl LocalStore {
    pub fn new(data_dir: impl Into<PathBuf>, base_url: impl Into<String>, secret: impl Into<String>) -> Self {
        Self {
            base_path: data_dir.into(),
            base_url: base_url.into(),
            secret: secret.into(),
        }
    }

    fn full_path(&self, key: &str) -> PathBuf {
        self.base_path.join(key)
    }

    fn sign_token(&self, key: &str, expires_at: usize) -> Result<String, StorageError> {
        let claims = UploadClaims {
            key: key.to_owned(),
            exp: expires_at,
        };
        let header = jwt::Header::default();
        let encoding_key = jwt::EncodingKey::from_secret(self.secret.as_bytes());
        jwt::encode(&header, &claims, &encoding_key).map_err(|_| StorageError::Config("token signing failed".into()))
    }
}

#[async_trait]
impl Storage for LocalStore {
    async fn presign_upload(&self, key: &str, content_type: &str) -> Result<UploadTarget, StorageError> {
        let path = self.full_path(key);
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }

        let expires_in_seconds = 3600;
        let expires_at = chrono::Utc::now()
            .checked_add_signed(chrono::Duration::seconds(expires_in_seconds as i64))
            .unwrap()
            .timestamp() as usize;

        let token = self.sign_token(key, expires_at)?;
        let encoded_key = base64::engine::general_purpose::URL_SAFE.encode(key.as_bytes());

        let url = format!(
            "{}/api/storage/{}?token={}",
            self.base_url, encoded_key, token,
        );

        let mut headers = HashMap::new();
        headers.insert("Content-Type".to_owned(), content_type.to_owned());

        Ok(UploadTarget {
            url,
            method: "PUT".to_owned(),
            headers,
            expires_in_seconds,
        })
    }

    async fn verify_upload(&self, key: &str, expected_size: i64) -> Result<(), StorageError> {
        let path = self.full_path(key);
        let metadata = tokio::fs::metadata(&path).await.map_err(|_| {
            StorageError::NotFound(format!("uploaded object {key}"))
        })?;
        let actual = metadata.len() as i64;
        if actual != expected_size {
            return Err(StorageError::SizeMismatch {
                expected: expected_size,
                actual,
            });
        }
        Ok(())
    }

    async fn put_object(&self, key: &str, _content_type: &str, data: &[u8]) -> Result<(), StorageError> {
        let path = self.full_path(key);
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        tokio::fs::write(&path, data).await?;
        Ok(())
    }

    fn verify_token(&self, token: &str, expected_key: &str) -> Result<(), StorageError> {
        let decoding_key = jwt::DecodingKey::from_secret(self.secret.as_bytes());
        let mut validation = jwt::Validation::default();
        validation.set_required_spec_claims(&["exp"]);
        let token_data: jwt::TokenData<UploadClaims> =
            jwt::decode(token, &decoding_key, &validation).map_err(|_| StorageError::InvalidToken)?;
        if token_data.claims.key != expected_key {
            return Err(StorageError::InvalidToken);
        }
        Ok(())
    }
}
