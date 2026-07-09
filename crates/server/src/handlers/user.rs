use crate::{AppState, queries};
use axum::{
    Json, Router,
    extract::{Query, State},
    routing::get,
};
use database::models::user::{User, UserFilter};
use serde::Serialize;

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
    State(AppState { db, .. }): State<AppState>,
    Query(filter): Query<UserFilter>,
) -> Json<Vec<UserResponse>> {
    let rows = queries::user::list_users(&db, filter).await;
    Json(rows.into_iter().map(UserResponse::from).collect())
}

pub fn user_routes() -> Router<AppState> {
    Router::new().route("/", get(get_user_list))
}
