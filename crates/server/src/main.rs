use auth::{AuthConfig, AuthService};
use database::Database;
use server::AppState;
use std::sync::Arc;
use storage::LocalStore;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "server=info".into()))
        .init();

    let db_url =
        std::env::var("DATABASE_URL").unwrap_or_else(|_| "sqlite:./dms.db?mode=rwc".to_owned());
    let jwt_secret = std::env::var("JWT_SECRET")
        .map_err(|_| anyhow::anyhow!("JWT_SECRET must be set to a strong random value"))?;
    if jwt_secret.len() < 32 {
        anyhow::bail!("JWT_SECRET must contain at least 32 characters");
    }

    let db = Database::connect(&db_url).await?;

    let storage_base_url =
        std::env::var("STORAGE_BASE_URL").unwrap_or_else(|_| "http://localhost:8080".to_owned());
    let storage_data_dir =
        std::env::var("STORAGE_DATA_DIR").unwrap_or_else(|_| "./data".to_owned());

    let local_store = LocalStore::new(&storage_data_dir, &storage_base_url, &jwt_secret);
    let storage: Arc<dyn storage::Storage> = Arc::new(local_store);

    let state = AppState {
        db,
        auth: AuthService::new(AuthConfig::new(jwt_secret, 24)),
        storage,
    };
    let app = server::build_app(state);
    let address = std::env::var("SERVER_ADDRESS").unwrap_or_else(|_| "0.0.0.0:8080".to_owned());
    let listener = tokio::net::TcpListener::bind(&address).await?;
    tracing::info!(%address, "DMS API listening");
    axum::serve(listener, app).await?;
    Ok(())
}
