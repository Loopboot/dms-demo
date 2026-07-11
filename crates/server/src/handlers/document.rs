use axum::{
    Json, Router,
    extract::{Path, State},
    http::HeaderMap,
    routing::{get, post},
};
use database::models::document::{Document, DocumentStatus};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use uuid::Uuid;

use crate::{AppState, errors::AppError, handlers::auth::authenticated_user};

const MAX_UPLOAD_BYTES: i64 = 100 * 1024 * 1024;

#[derive(Debug, Deserialize)]
pub struct InitiateUploadRequest {
    pub name: String,
    pub content_type: String,
    pub size_bytes: i64,
}

#[derive(Debug, Serialize)]
pub struct InitiateUploadResponse {
    pub document: Document,
    pub upload_url: String,
    pub method: &'static str,
    pub headers: HashMap<String, String>,
    pub expires_in_seconds: u64,
}

async fn initiate_upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(request): Json<InitiateUploadRequest>,
) -> Result<Json<InitiateUploadResponse>, AppError> {
    let user = authenticated_user(&headers, &state).await?;
    let name = validate_file_name(&request.name)?;
    let content_type = validate_content_type(&request.content_type)?;
    if !(1..=MAX_UPLOAD_BYTES).contains(&request.size_bytes) {
        return Err(AppError::Validation(format!(
            "File size must be between 1 byte and {MAX_UPLOAD_BYTES} bytes"
        )));
    }

    let object_key = format!("users/{}/{}/{}", user.id, Uuid::new_v4(), name);
    let target = state
        .storage
        .presign_upload(&object_key, content_type)
        .await?;
    let document = state
        .db
        .create_document_upload(user.id, name, &object_key, content_type, request.size_bytes)
        .await?;

    Ok(Json(InitiateUploadResponse {
        document,
        upload_url: target.url,
        method: "PUT",
        headers: target.headers,
        expires_in_seconds: target.expires_in_seconds,
    }))
}

async fn complete_upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Json<DocumentStatus>, AppError> {
    let user = authenticated_user(&headers, &state).await?;
    let document = state.db.query_document_by_id(id).await?;
    require_document_access(&document, user.id, user.is_admin())?;

    state
        .storage
        .verify_upload(&document.object_key, document.size_bytes)
        .await?;
    Ok(Json(state.db.queue_document_processing(id).await?))
}

async fn get_status(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<Json<DocumentStatus>, AppError> {
    let user = authenticated_user(&headers, &state).await?;
    let document = state.db.query_document_by_id(id).await?;
    require_document_access(&document, user.id, user.is_admin())?;
    Ok(Json(state.db.query_document_status(id).await?))
}

async fn list_documents(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Vec<Document>>, AppError> {
    let user = authenticated_user(&headers, &state).await?;
    Ok(Json(state.db.query_documents_for_owner(user.id).await?))
}

fn require_document_access(
    document: &Document,
    user_id: i64,
    is_admin: bool,
) -> Result<(), AppError> {
    if document.owner_id != user_id && !is_admin {
        return Err(AppError::Forbidden);
    }
    Ok(())
}

fn validate_file_name(name: &str) -> Result<&str, AppError> {
    let name = name.trim();
    if name.is_empty()
        || name.len() > 255
        || name.contains(['/', '\\', '\0'])
        || name == "."
        || name == ".."
    {
        return Err(AppError::Validation(
            "A valid file name is required".to_owned(),
        ));
    }
    Ok(name)
}

fn validate_content_type(content_type: &str) -> Result<&str, AppError> {
    let content_type = content_type.trim();
    if content_type.is_empty()
        || content_type.len() > 255
        || !content_type.contains('/')
        || content_type.contains(['\r', '\n'])
    {
        return Err(AppError::Validation(
            "A valid content type is required".to_owned(),
        ));
    }
    Ok(content_type)
}

pub fn document_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(list_documents))
        .route("/uploads", post(initiate_upload))
        .route("/{id}/complete", post(complete_upload))
        .route("/{id}/status", get(get_status))
}
