pub mod errors;
pub mod handlers;

use auth::AuthService;
use axum::{Json, Router, http::StatusCode, routing::get};
use database::Database;
use serde::Serialize;
use std::{path::PathBuf, sync::Arc};
use storage::Storage;
use tower_http::{
    cors::{Any, CorsLayer},
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};

#[derive(Debug, Serialize)]
struct Health {
    status: &'static str,
}

async fn health() -> Json<Health> {
    Json(Health { status: "ok" })
}

async fn api_not_found() -> (StatusCode, Json<serde_json::Value>) {
    (
        StatusCode::NOT_FOUND,
        Json(serde_json::json!({
            "success": false,
            "error": "API endpoint not found",
        })),
    )
}

#[derive(Clone)]
pub struct AppState {
    pub db: Database,
    pub auth: AuthService,
    pub storage: Arc<dyn Storage>,
}

pub fn build_app(state: AppState) -> Router {
    let public = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("public");

    let api = Router::new()
        .nest("/auth", handlers::auth::auth_routes())
        .nest("/users", handlers::user::user_routes())
        .nest("/documents", handlers::document::document_routes())
        .nest("/storage", handlers::storage::storage_routes())
        .fallback(api_not_found);

    Router::new()
        .route("/health", get(health))
        .nest("/api", api)
        .with_state(state)
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_headers(Any)
                .allow_methods(Any),
        )
        .layer(TraceLayer::new_for_http())
        .fallback_service(
            ServeDir::new(&public).fallback(ServeFile::new(public.join("index.html"))),
        )
}
