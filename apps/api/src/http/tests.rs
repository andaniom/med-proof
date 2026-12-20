use axum::{
    Router,
    body::{Body, to_bytes},
    http::{HeaderMap, Method, Request, StatusCode, header},
};
use chrono::DateTime;
use serde_json::{Value, json};
use sqlx::postgres::PgPoolOptions;
use tower::ServiceExt;
use uuid::Uuid;

use super::{REQUEST_ID_HEADER, router};

async fn app_without_database() -> Router {
    let pool = PgPoolOptions::new()
        .connect_lazy("postgresql://localhost/medproof")
        .unwrap();
    pool.close().await;
    router(pool, None, None)
}

async fn request(app: Router, method: Method, path: &str) -> (StatusCode, HeaderMap, Value) {
    let response = app
        .oneshot(
            Request::builder()
                .method(method)
                .uri(path)
                .header(REQUEST_ID_HEADER, "client-controlled")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let (parts, body) = response.into_parts();
    let payload: Value = serde_json::from_slice(&to_bytes(body, 4096).await.unwrap()).unwrap();
    let request_id = parts.headers[REQUEST_ID_HEADER].to_str().unwrap();
    assert!(Uuid::parse_str(request_id).is_ok());
    assert_eq!(payload["meta"]["request_id"], request_id);
    assert_eq!(parts.headers[header::CACHE_CONTROL], "no-store");
    assert_eq!(parts.headers[header::CONTENT_TYPE], "application/json");
    (parts.status, parts.headers, payload)
}

#[tokio::test]
async fn liveness_uses_success_envelope_without_a_database() {
    let app = app_without_database().await;
    let (status, _, body) = request(app, Method::GET, "/api/v1/health/live").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["success"], true);
    assert_eq!(body["data"], json!({"status": "live"}));
    let timestamp = body["meta"]["timestamp"].as_str().unwrap();
    assert!(timestamp.ends_with('Z'));
    assert!(DateTime::parse_from_rfc3339(timestamp).is_ok());
    assert!(body.get("error").is_none());
}

#[tokio::test]
async fn readiness_redacts_database_failure() {
    let app = app_without_database().await;
    let (status, _, body) = request(app, Method::GET, "/api/v1/health/ready").await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(body["success"], false);
    assert_eq!(
        body["error"],
        json!({"code": "SERVICE_NOT_READY", "message": "Service is not ready", "details": []}),
    );
    assert!(body.get("data").is_none());
}

#[tokio::test]
async fn missing_route_uses_error_envelope() {
    let app = app_without_database().await;
    let (status, _, body) = request(app, Method::GET, "/api/v1/missing").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"]["code"], "ROUTE_NOT_FOUND");
}

#[tokio::test]
async fn unsupported_method_preserves_allow_header_and_uses_error_envelope() {
    let app = app_without_database().await;
    let (status, headers, body) = request(app, Method::POST, "/api/v1/health/live").await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(headers[header::ALLOW], "GET,HEAD");
    assert_eq!(body["error"]["code"], "METHOD_NOT_ALLOWED");
}

#[tokio::test]
async fn session_endpoints_reject_malformed_and_unconfigured_requests() {
    let app = app_without_database().await;
    for (path, body, expected, code) in [
        (
            "/api/v1/auth/login",
            "{}",
            StatusCode::BAD_REQUEST,
            "INVALID_REQUEST",
        ),
        (
            "/api/v1/auth/refresh",
            r#"{"refresh_token":""}"#,
            StatusCode::BAD_REQUEST,
            "INVALID_REQUEST",
        ),
        (
            "/api/v1/auth/logout",
            r#"{"refresh_token":"synthetic"}"#,
            StatusCode::SERVICE_UNAVAILABLE,
            "AUTHENTICATION_UNAVAILABLE",
        ),
    ] {
        let response = app
            .clone()
            .oneshot(
                Request::builder()
                    .method(Method::POST)
                    .uri(path)
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(body))
                    .unwrap(),
            )
            .await
            .unwrap();
        let (parts, body) = response.into_parts();
        let payload: Value = serde_json::from_slice(&to_bytes(body, 4096).await.unwrap()).unwrap();
        assert_eq!(parts.status, expected);
        assert_eq!(parts.headers[header::CACHE_CONTROL], "no-store");
        assert_eq!(payload["success"], false);
        assert_eq!(payload["error"]["code"], code);
    }
}
