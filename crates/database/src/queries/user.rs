use crate::Database;
use crate::errors::DatabaseError;
use crate::models::user::{ROLE_ADMIN, ROLE_USER, STATUS_ACTIVE, STATUS_PENDING, User, UserFilter};

impl Database {
    pub async fn create_pending_user(
        &self,
        name: &str,
        email: &str,
        password_hash: &str,
    ) -> Result<User, DatabaseError> {
        let result = sqlx::query(
            "INSERT INTO users (name, email, password_hash, role, status) VALUES (?, ?, ?, ?, ?)",
        )
        .bind(name)
        .bind(email)
        .bind(password_hash)
        .bind(ROLE_USER)
        .bind(STATUS_PENDING)
        .execute(&self.pool)
        .await;

        match result {
            Ok(result) => self.query_user_by_id(result.last_insert_rowid()).await,
            Err(error) if is_unique_violation(&error) => Err(DatabaseError::DuplicateUser),
            Err(error) => Err(DatabaseError::Sqlx(error)),
        }
    }

    pub async fn bootstrap_admin(
        &self,
        name: &str,
        email: &str,
        password_hash: &str,
    ) -> Result<User, DatabaseError> {
        sqlx::query(
            r#"
            INSERT INTO users (name, email, password_hash, role, status)
            VALUES (?, ?, ?, ?, ?)
            ON CONFLICT(email) DO UPDATE SET
                name = excluded.name,
                password_hash = excluded.password_hash,
                role = excluded.role,
                status = excluded.status,
                updated_at = CURRENT_TIMESTAMP
            "#,
        )
        .bind(name)
        .bind(email)
        .bind(password_hash)
        .bind(ROLE_ADMIN)
        .bind(STATUS_ACTIVE)
        .execute(&self.pool)
        .await?;

        self.query_user_by_email(email).await
    }

    pub async fn query_users(&self, filter: UserFilter) -> Result<Vec<User>, DatabaseError> {
        let mut builder = sqlx::QueryBuilder::new(
            "SELECT id, name, email, password_hash, role, status, created_at, updated_at FROM users WHERE 1=1",
        );

        if let Some(email) = filter.email {
            builder.push(" AND email LIKE ");
            builder.push_bind(format!("%{email}%"));
        }
        if let Some(status) = filter.status {
            builder.push(" AND status = ");
            builder.push_bind(status);
        }
        builder.push(" ORDER BY created_at DESC, id DESC");

        Ok(builder
            .build_query_as::<User>()
            .fetch_all(&self.pool)
            .await?)
    }

    pub async fn query_user_by_email(&self, email: &str) -> Result<User, DatabaseError> {
        sqlx::query_as(
            "SELECT id, name, email, password_hash, role, status, created_at, updated_at FROM users WHERE email = ? COLLATE NOCASE",
        )
        .bind(email)
        .fetch_one(&self.pool)
        .await
        .map_err(map_not_found)
    }

    pub async fn query_user_by_id(&self, id: i64) -> Result<User, DatabaseError> {
        sqlx::query_as(
            "SELECT id, name, email, password_hash, role, status, created_at, updated_at FROM users WHERE id = ?",
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await
        .map_err(map_not_found)
    }

    pub async fn set_user_activation(&self, id: i64, active: bool) -> Result<User, DatabaseError> {
        let status = if active {
            STATUS_ACTIVE
        } else {
            STATUS_PENDING
        };
        let result =
            sqlx::query("UPDATE users SET status = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ?")
                .bind(status)
                .bind(id)
                .execute(&self.pool)
                .await?;

        if result.rows_affected() == 0 {
            return Err(DatabaseError::UserNotFound);
        }
        self.query_user_by_id(id).await
    }
}

fn map_not_found(error: sqlx::Error) -> DatabaseError {
    match error {
        sqlx::Error::RowNotFound => DatabaseError::UserNotFound,
        error => DatabaseError::Sqlx(error),
    }
}

fn is_unique_violation(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .is_some_and(|error| error.is_unique_violation())
}
