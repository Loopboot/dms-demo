use axum::{
    Json, Router,
    extract::{Query, State},
    routing::get,
};
use serde::Serialize;

use database::Database;
use database::models::user::{User, UserFilter};

#[derive(Serialize)]
pub struct UserResponse {
    pub id: u64,
    pub username: String,
}

impl From<User> for UserResponse {
    fn from(u: User) -> Self {
        Self {
            id: u.id,
            username: u.username,
        }
    }
}

async fn get_user_list(
    Query(filter): Query<UserFilter>,
    State(db): State<Database>,
) -> Json<Vec<UserResponse>> {
    let users = db.query_users(filter).await.unwrap_or_default();
    Json(users.into_iter().map(UserResponse::from).collect())
}

pub fn user_routes() -> Router<Database> {
    Router::new().route("/", get(get_user_list))
}
