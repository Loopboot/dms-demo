use crate::Database;
use crate::models::user::{User, UserFilter};

impl Database {
    pub async fn query_users(&self, filter: UserFilter) -> Result<Vec<User>, sqlx::Error> {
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
