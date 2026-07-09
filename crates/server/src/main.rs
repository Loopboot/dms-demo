use auth::{AuthConfig, AuthService};
use database::Database;
use server::AppState;

#[tokio::main]
async fn main() {
    let db_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:./dms.db?mode=rwc".to_string());

    let db = Database::connect(&db_url)
        .await
        .expect("Failed to connect to the database");

    let auth = AuthService::new(AuthConfig::default());

    let state = AppState { db, auth };

    let app = server::build_app(state);

    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
