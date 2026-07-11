pub mod error;
pub mod local;

use std::collections::HashMap;

use async_trait::async_trait;

pub use error::StorageError;
pub use local::LocalStore;

pub struct UploadTarget {
    pub url: String,
    pub method: String,
    pub headers: HashMap<String, String>,
    pub expires_in_seconds: u64,
}

#[async_trait]
pub trait Storage: Send + Sync {
    async fn presign_upload(&self, key: &str, content_type: &str) -> Result<UploadTarget, StorageError>;
    async fn verify_upload(&self, key: &str, expected_size: i64) -> Result<(), StorageError>;
    async fn put_object(&self, key: &str, content_type: &str, data: &[u8]) -> Result<(), StorageError>;
    fn verify_token(&self, token: &str, expected_key: &str) -> Result<(), StorageError>;
}
