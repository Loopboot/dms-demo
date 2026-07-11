#[cfg(test)]
mod api {
    use auth::{AuthConfig, AuthService};
    use axum::{
        Router,
        body::Body,
        http::{Request, StatusCode, header},
    };
    use database::Database;
    use http_body_util::BodyExt;
    use serde_json::{Value, json};
    use server::AppState;
    use std::sync::Arc;
    use storage::LocalStore;
    use tower::ServiceExt;

    async fn test_app() -> Router {
        let db = Database::connect("sqlite::memory:").await.unwrap();
        let admin_hash = AuthService::hash_password("admin-password").unwrap();
        db.bootstrap_admin("Test Administrator", "admin@example.com", &admin_hash)
            .await
            .unwrap();

        let storage: Arc<dyn storage::Storage> = Arc::new(LocalStore::new(
            "/tmp/dms-test-data",
            "http://localhost:8080",
            "test-secret-that-is-long-enough-for-jwt",
        ));

        server::build_app(AppState {
            db,
            auth: AuthService::new(AuthConfig::new(
                "test-secret-that-is-long-enough-for-jwt",
                1,
            )),
            storage,
        })
    }

    fn json_request(method: &str, uri: &str, body: Value, token: Option<&str>) -> Request<Body> {
        let mut builder = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::CONTENT_TYPE, "application/json");
        if let Some(token) = token {
            builder = builder.header(header::AUTHORIZATION, format!("Bearer {token}"));
        }
        builder.body(Body::from(body.to_string())).unwrap()
    }

    async fn response_json(response: axum::response::Response) -> Value {
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        serde_json::from_slice(&bytes).unwrap()
    }

    async fn login(app: &Router, email: &str, password: &str) -> (StatusCode, Value) {
        let response = app
            .clone()
            .oneshot(json_request(
                "POST",
                "/api/auth/login",
                json!({ "email": email, "password": password }),
                None,
            ))
            .await
            .unwrap();
        let status = response.status();
        (status, response_json(response).await)
    }

    #[tokio::test]
    async fn health_endpoint_is_available() {
        let response = test_app()
            .await
            .oneshot(Request::get("/health").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(response_json(response).await, json!({ "status": "ok" }));
    }

    #[tokio::test]
    async fn registration_requires_activation_before_login() {
        let app = test_app().await;
        let registration = app
            .clone()
            .oneshot(json_request(
                "POST",
                "/api/auth/register",
                json!({
                    "name": "Document User",
                    "email": "user@example.com",
                    "password": "user-password"
                }),
                None,
            ))
            .await
            .unwrap();
        assert_eq!(registration.status(), StatusCode::CREATED);
        let registered = response_json(registration).await;
        assert_eq!(registered["status"], "pending");
        let user_id = registered["id"].as_i64().unwrap();

        let duplicate = app
            .clone()
            .oneshot(json_request(
                "POST",
                "/api/auth/register",
                json!({
                    "name": "Duplicate",
                    "email": "USER@example.com",
                    "password": "user-password"
                }),
                None,
            ))
            .await
            .unwrap();
        assert_eq!(duplicate.status(), StatusCode::CONFLICT);

        let (pending_status, _) = login(&app, "user@example.com", "user-password").await;
        assert_eq!(pending_status, StatusCode::FORBIDDEN);

        let unauthorized_list = app
            .clone()
            .oneshot(Request::get("/api/users").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(unauthorized_list.status(), StatusCode::UNAUTHORIZED);

        let (admin_status, admin_login) = login(&app, "admin@example.com", "admin-password").await;
        assert_eq!(admin_status, StatusCode::OK);
        let admin_token = admin_login["token"].as_str().unwrap();

        let current_user = app
            .clone()
            .oneshot(
                Request::get("/api/auth/me")
                    .header(header::AUTHORIZATION, format!("Bearer {admin_token}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(current_user.status(), StatusCode::OK);
        let current_user = response_json(current_user).await;
        assert_eq!(current_user["email"], "admin@example.com");
        assert_eq!(current_user["role"], "admin");
        assert!(current_user.get("password_hash").is_none());

        let activation = app
            .clone()
            .oneshot(json_request(
                "PATCH",
                &format!("/api/users/{user_id}/activation"),
                json!({ "active": true }),
                Some(admin_token),
            ))
            .await
            .unwrap();
        assert_eq!(activation.status(), StatusCode::OK);
        assert_eq!(response_json(activation).await["status"], "active");

        let (user_status, user_login) = login(&app, "user@example.com", "user-password").await;
        assert_eq!(user_status, StatusCode::OK);
        assert_eq!(user_login["token_type"], "Bearer");
        let user_token = user_login["token"].as_str().unwrap();

        let forbidden_list = app
            .clone()
            .oneshot(
                Request::get("/api/users")
                    .header(header::AUTHORIZATION, format!("Bearer {user_token}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(forbidden_list.status(), StatusCode::FORBIDDEN);

        let admin_list = app
            .oneshot(
                Request::get("/api/users")
                    .header(header::AUTHORIZATION, format!("Bearer {admin_token}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(admin_list.status(), StatusCode::OK);
        let users = response_json(admin_list).await;
        assert_eq!(users.as_array().unwrap().len(), 2);
        assert!(users[0].get("password_hash").is_none());
    }
}
