use auth::AuthService;
use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode, header::AUTHORIZATION},
    routing::{get, post},
};
use database::{errors::DatabaseError, models::user::User};
use serde::{Deserialize, Serialize};

use crate::{AppState, errors::AppError, handlers::user::UserResponse};

#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub name: String,
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct RegisterResponse {
    pub id: i64,
    pub status: String,
    pub message: &'static str,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub token_type: &'static str,
}

async fn register(
    State(AppState { db, .. }): State<AppState>,
    Json(request): Json<RegisterRequest>,
) -> Result<(StatusCode, Json<RegisterResponse>), AppError> {
    let name = request.name.trim();
    let email = request.email.trim().to_lowercase();
    validate_registration(name, &email, &request.password)?;

    let password_hash = AuthService::hash_password(&request.password)?;
    let user = db.create_pending_user(name, &email, &password_hash).await?;

    Ok((
        StatusCode::CREATED,
        Json(RegisterResponse {
            id: user.id,
            status: user.status,
            message: "Account created and pending administrator activation",
        }),
    ))
}

async fn login(
    State(AppState { db, auth, .. }): State<AppState>,
    Json(request): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    let email = request.email.trim().to_lowercase();
    let user = db
        .query_user_by_email(&email)
        .await
        .map_err(map_auth_lookup_error)?;

    AuthService::verify_password(&request.password, &user.password_hash)?;
    if !user.is_active() {
        return Err(AppError::PendingActivation);
    }

    let token = auth.create_token(user.id, &user.role)?;
    Ok(Json(LoginResponse {
        token,
        token_type: "Bearer",
    }))
}

async fn current_user(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<UserResponse>, AppError> {
    let user = authenticated_user(&headers, &state).await?;
    Ok(Json(UserResponse::from(user)))
}

pub(crate) async fn authenticated_user(
    headers: &HeaderMap,
    state: &AppState,
) -> Result<User, AppError> {
    let value = headers
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .ok_or(AppError::Unauthorized)?;
    let token = value
        .strip_prefix("Bearer ")
        .ok_or(AppError::Unauthorized)?;
    let claims = state.auth.verify_token(token)?;
    let user = state
        .db
        .query_user_by_id(claims.sub)
        .await
        .map_err(map_auth_lookup_error)?;

    if !user.is_active() {
        return Err(AppError::PendingActivation);
    }
    Ok(user)
}

fn map_auth_lookup_error(error: DatabaseError) -> AppError {
    match error {
        DatabaseError::UserNotFound => AppError::Unauthorized,
        error => AppError::from(error),
    }
}

fn validate_registration(name: &str, email: &str, password: &str) -> Result<(), AppError> {
    if name.len() < 2 || name.len() > 100 {
        return Err(AppError::Validation(
            "Name must be between 2 and 100 characters".to_owned(),
        ));
    }
    let valid_email = email
        .split_once('@')
        .is_some_and(|(local, domain)| !local.is_empty() && domain.contains('.'));
    if !valid_email || email.len() > 254 {
        return Err(AppError::Validation(
            "A valid email address is required".to_owned(),
        ));
    }
    if password.len() < 8 || password.len() > 128 {
        return Err(AppError::Validation(
            "Password must be between 8 and 128 characters".to_owned(),
        ));
    }
    Ok(())
}

pub fn auth_routes() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/me", get(current_user))
}
