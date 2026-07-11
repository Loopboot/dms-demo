use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::HeaderMap,
    routing::{get, patch},
};
use database::models::user::{User, UserFilter};
use serde::{Deserialize, Serialize};

use crate::{AppState, errors::AppError, handlers::auth::authenticated_user};

#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub role: String,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

impl From<User> for UserResponse {
    fn from(user: User) -> Self {
        Self {
            id: user.id,
            name: user.name,
            email: user.email,
            role: user.role,
            status: user.status,
            created_at: user.created_at,
            updated_at: user.updated_at,
        }
    }
}

#[derive(Debug, Deserialize)]
pub struct ActivationRequest {
    pub active: bool,
}

async fn get_user_list(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(filter): Query<UserFilter>,
) -> Result<Json<Vec<UserResponse>>, AppError> {
    require_admin(&headers, &state).await?;
    let users = state.db.query_users(filter).await?;
    Ok(Json(users.into_iter().map(UserResponse::from).collect()))
}

async fn set_activation(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(request): Json<ActivationRequest>,
) -> Result<Json<UserResponse>, AppError> {
    let admin = require_admin(&headers, &state).await?;
    if admin.id == id && !request.active {
        return Err(AppError::Validation(
            "Administrators cannot deactivate their own account".to_owned(),
        ));
    }
    let user = state.db.set_user_activation(id, request.active).await?;
    Ok(Json(UserResponse::from(user)))
}

async fn require_admin(headers: &HeaderMap, state: &AppState) -> Result<User, AppError> {
    let user = authenticated_user(headers, state).await?;
    if !user.is_admin() {
        return Err(AppError::Forbidden);
    }
    Ok(user)
}

pub fn user_routes() -> Router<AppState> {
    Router::new()
        .route("/", get(get_user_list))
        .route("/{id}/activation", patch(set_activation))
}
