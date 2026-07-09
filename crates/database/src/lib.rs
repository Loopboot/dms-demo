pub mod models;
pub mod queries;
use sqlx::SqlitePool;

#[derive(Debug, Clone)]
pub struct Database {
    pool: SqlitePool,
}

impl Database {
    pub async fn connect(url: &str) -> Result<Self, sqlx::Error> {
        Ok(Self {
            pool: SqlitePool::connect(url).await?,
        })
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }
}
