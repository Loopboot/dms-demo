use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use database::Database;
use http_body_util::BodyExt;
use serde::Deserialize;
use tower::ServiceExt;

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
struct UserResponse {
    id: u64,
    username: String,
}

async fn setup_app() -> axum::Router {
    let db = Database::connect("sqlite::memory:").await.unwrap();

    sqlx::query(
        "CREATE TABLE users (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            username TEXT NOT NULL,
            password TEXT NOT NULL
        )",
    )
    .execute(db.pool())
    .await
    .unwrap();

    for (username, password) in &[
        ("alice", "pass1"),
        ("bob", "pass2"),
        ("charlie", "pass3"),
        ("alex", "pass4"),
        ("alicia", "pass5"),
    ] {
        sqlx::query("INSERT INTO users (username, password) VALUES (?, ?)")
            .bind(username)
            .bind(password)
            .execute(db.pool())
            .await
            .unwrap();
    }

    server::build_app(db)
}

#[tokio::test]
async fn get_all_users() {
    let app = setup_app().await;
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/users")
                .body(Body::from(""))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let users: Vec<UserResponse> = serde_json::from_slice(&body).unwrap();
    assert_eq!(users.len(), 5);
}

#[tokio::test]
async fn filter_users_by_username() {
    let app = setup_app().await;
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/users?username=bob")
                .body(Body::from(""))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let users: Vec<UserResponse> = serde_json::from_slice(&body).unwrap();
    assert_eq!(users.len(), 1);
    assert_eq!(users[0].username, "bob");
}

#[tokio::test]
async fn filter_users_by_id() {
    let app = setup_app().await;
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/users?id=3")
                .body(Body::from(""))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let users: Vec<UserResponse> = serde_json::from_slice(&body).unwrap();
    assert_eq!(users.len(), 1);
    assert_eq!(users[0].username, "charlie");
}

#[tokio::test]
async fn filter_users_no_match() {
    let app = setup_app().await;
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/users?username=nonexistent")
                .body(Body::from(""))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let users: Vec<UserResponse> = serde_json::from_slice(&body).unwrap();
    assert!(users.is_empty());
}

#[tokio::test]
async fn filter_users_partial_username() {
    let app = setup_app().await;
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/users?username=ali")
                .body(Body::from(""))
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let users: Vec<UserResponse> = serde_json::from_slice(&body).unwrap();
    assert_eq!(users.len(), 2);
    assert!(users.iter().all(|u| u.username.contains("ali")));
}

#[tokio::test]
async fn response_excludes_password() {
    let app = setup_app().await;
    let response = app
        .oneshot(
            Request::builder()
                .uri("/api/users?username=bob")
                .body(Body::from(""))
                .unwrap(),
        )
        .await
        .unwrap();

    let body = response.into_body().collect().await.unwrap().to_bytes();
    let body_str = String::from_utf8(body.to_vec()).unwrap();
    assert!(!body_str.contains("password"));
    assert!(!body_str.contains("pass2"));
}
