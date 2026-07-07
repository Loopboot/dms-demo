pub mod models;

use models::user::{User, UserFilter};
use sqlx::SqlitePool;

#[derive(Clone)]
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

    pub async fn query_users(
        &self,
        filter: UserFilter,
    ) -> Result<Vec<User>, sqlx::Error> {
        let mut builder =
            sqlx::QueryBuilder::new("SELECT id, username, password FROM users WHERE 1=1");

        if let Some(ref username) = filter.username {
            builder.push(" AND username LIKE ");
            builder.push_bind(format!("%{}%", username));
        }

        if let Some(id) = filter.id {
            builder.push(" AND id = ");
            builder.push_bind(id as i64);
        }

        builder.build_query_as::<User>().fetch_all(&self.pool).await
    }
}
