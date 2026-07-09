use database::{
    Database,
    models::user::{User, UserFilter},
};

pub async fn list_users(db: &Database, filter: UserFilter) -> Vec<User> {
    db.query_users(filter).await.unwrap_or_default()
}
