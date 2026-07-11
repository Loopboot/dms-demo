use axum::{
    Router,
    body::Body,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    routing::put,
};
use base64::Engine;
use serde::Deserialize;

use crate::{AppState, errors::AppError};

#[derive(Debug, Deserialize)]
pub struct UploadQuery {
    pub token: String,
}

async fn upload_object(
    State(state): State<AppState>,
    Path(encoded_key): Path<String>,
    Query(query): Query<UploadQuery>,
    headers: HeaderMap,
    body: Body,
) -> Result<StatusCode, AppError> {
    let key = base64::engine::general_purpose::URL_SAFE
        .decode(&encoded_key)
        .map_err(|_| AppError::Validation("Invalid storage key".to_owned()))?;
    let key = String::from_utf8(key)
        .map_err(|_| AppError::Validation("Invalid storage key encoding".to_owned()))?;

    state.storage.verify_token(&query.token, &key)?;

    let content_type = headers
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("application/octet-stream")
        .to_owned();

    let data = axum::body::to_bytes(body, 100 * 1024 * 1024)
        .await
        .map_err(|e| AppError::Validation(format!("Failed to read request body: {e}")))?;

    state
        .storage
        .put_object(&key, &content_type, &data)
        .await?;

    Ok(StatusCode::OK)
}

pub fn storage_routes() -> Router<AppState> {
    Router::new().route("/{key}", put(upload_object))
}
