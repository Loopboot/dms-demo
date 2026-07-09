pub mod handlers;
pub mod queries;
use auth::AuthService;
use axum::{Json, Router, routing::get};
use database::Database;
use serde::Serialize;
use std::path::PathBuf;
use tower_http::services::{ServeDir, ServeFile};

#[derive(Serialize)]
struct Health {
    status: &'static str,
}

async fn health() -> Json<Health> {
    Json(Health { status: "ok" })
}

#[derive(Debug, Clone)]
pub struct AppState {
    pub db: Database,
    pub auth: AuthService,
}

pub fn build_app(app: AppState) -> Router {
    let public = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("public");

    Router::new()
        .route("/health", get(health))
        .nest("/api/users", handlers::user::user_routes())
        .with_state(app)
        .fallback_service(
            ServeDir::new(&public).fallback(ServeFile::new(public.join("index.html"))),
        )
}
