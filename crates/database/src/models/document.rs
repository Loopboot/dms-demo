use serde::Serialize;
use sqlx::FromRow;

pub const DOCUMENT_AWAITING_UPLOAD: &str = "awaiting_upload";
pub const DOCUMENT_QUEUED: &str = "queued";

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Document {
    pub id: i64,
    pub owner_id: i64,
    pub name: String,
    pub object_key: String,
    pub content_type: String,
    pub size_bytes: i64,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct DocumentStatus {
    pub id: i64,
    pub status: String,
    pub job_status: Option<String>,
    pub updated_at: String,
}
