use database::Database;

#[tokio::main]
async fn main() {
    let db_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "sqlite:./dms.db?mode=rwc".to_string());
    let db = Database::connect(&db_url)
        .await
        .expect("Failed to connect to the database");

    let app = server::build_app(db);
    let listener = tokio::net::TcpListener::bind("0.0.0.0:8080").await.unwrap();

    axum::serve(listener, app).await.unwrap();
}
