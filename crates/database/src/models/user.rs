use serde::{Deserialize, Serialize};
use sqlx::FromRow;

#[derive(Debug, Clone, FromRow, Serialize)]
pub struct User {
    pub id: u64,
    pub username: String,
    pub password: String,
}

#[derive(Debug, Default, Deserialize)]
pub struct UserFilter {
    pub username: Option<String>,
    pub id: Option<u64>,
}
