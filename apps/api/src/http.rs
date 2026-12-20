mod auth;
mod response;
mod sessions;

use std::sync::Arc;
use std::time::{Duration, Instant};

use axum::{
    Extension, Router,
    extract::{DefaultBodyLimit, MatchedPath, Request, State},
    http::{HeaderValue, StatusCode, header::CACHE_CONTROL},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use self::response::ApiResponse;
use crate::oidc::Verifier;
use crate::session::SessionProvider;

const REQUEST_ID_HEADER: &str = "x-request-id";

#[derive(Clone, Copy)]
struct RequestId(Uuid);

#[derive(Serialize)]
struct Health {
    status: &'static str,
}

pub fn router(
    pool: PgPool,
    verifier: Option<Verifier>,
    sessions: Option<SessionProvider>,
) -> Router {
    Router::new()
        .route("/api/v1/health/live", get(live))
        .route("/api/v1/health/ready", get(ready))
        .route("/api/v1/auth/me", get(auth::me))
        .route("/api/v1/auth/login", post(sessions::login))
        .route("/api/v1/auth/refresh", post(sessions::refresh))
        .route("/api/v1/auth/logout", post(sessions::logout))
        .fallback(not_found)
        .method_not_allowed_fallback(method_not_allowed)
        .layer(Extension(verifier.map(Arc::new)))
        .layer(Extension(sessions.map(Arc::new)))
        .layer(DefaultBodyLimit::max(32 * 1024))
        .layer(middleware::from_fn(track_request))
        .with_state(pool)
}

async fn live(Extension(request_id): Extension<RequestId>) -> impl IntoResponse {
    ApiResponse::ok(request_id.0, Health { status: "live" })
}

async fn ready(
    State(pool): State<PgPool>,
    Extension(request_id): Extension<RequestId>,
) -> Response {
    let check = tokio::time::timeout(
        Duration::from_secs(2),
        sqlx::query("SELECT 1").execute(&pool),
    )
    .await;

    match check {
        Ok(Ok(_)) => ApiResponse::ok(request_id.0, Health { status: "ready" }).into_response(),
        _ => ApiResponse::error(
            request_id.0,
            StatusCode::SERVICE_UNAVAILABLE,
            "SERVICE_NOT_READY",
            "Service is not ready",
        )
        .into_response(),
    }
}

async fn not_found(Extension(request_id): Extension<RequestId>) -> impl IntoResponse {
    ApiResponse::error(
        request_id.0,
        StatusCode::NOT_FOUND,
        "ROUTE_NOT_FOUND",
        "Route not found",
    )
}

async fn method_not_allowed(Extension(request_id): Extension<RequestId>) -> impl IntoResponse {
    ApiResponse::error(
        request_id.0,
        StatusCode::METHOD_NOT_ALLOWED,
        "METHOD_NOT_ALLOWED",
        "Method not allowed",
    )
}

async fn track_request(mut request: Request, next: Next) -> Response {
    let request_id = Uuid::new_v4();
    let route = request.extensions().get::<MatchedPath>().cloned();
    let method = request.method().clone();
    request.extensions_mut().insert(RequestId(request_id));

    let start = Instant::now();
    let mut response = next.run(request).await;
    response.headers_mut().insert(
        REQUEST_ID_HEADER,
        HeaderValue::from_str(&request_id.to_string()).expect("UUID is a valid header value"),
    );
    response
        .headers_mut()
        .insert(CACHE_CONTROL, HeaderValue::from_static("no-store"));

    tracing::info!(
        %request_id,
        %method,
        route = route.as_ref().map_or("<unmatched>", MatchedPath::as_str),
        status = response.status().as_u16(),
        latency_ms = start.elapsed().as_secs_f64() * 1_000.0,
        "request completed"
    );
    response
}

#[cfg(test)]
mod tests;
