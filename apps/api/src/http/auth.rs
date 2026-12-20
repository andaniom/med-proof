use std::{sync::Arc, time::Duration};

use axum::{
    Extension,
    extract::State,
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use sqlx::PgPool;
use uuid::Uuid;

use super::{RequestId, response::ApiResponse};
use crate::oidc::{Verifier, VerifyError};

#[derive(Serialize)]
struct Account {
    id: Uuid,
    email: Option<String>,
}

pub(super) async fn me(
    State(pool): State<PgPool>,
    Extension(request_id): Extension<RequestId>,
    Extension(verifier): Extension<Option<Arc<Verifier>>>,
    headers: HeaderMap,
) -> Response {
    let mut values = headers.get_all(header::AUTHORIZATION).iter();
    let Some(value) = values.next() else {
        return unauthorized(request_id, false);
    };
    if values.next().is_some() {
        return unauthorized(request_id, true);
    }
    let Ok(value) = value.to_str() else {
        return unauthorized(request_id, true);
    };
    let mut parts = value.split_ascii_whitespace();
    if !parts
        .next()
        .is_some_and(|scheme| scheme.eq_ignore_ascii_case("Bearer"))
    {
        return unauthorized(request_id, false);
    }
    let (Some(token), None) = (parts.next(), parts.next()) else {
        return unauthorized(request_id, true);
    };
    let Some(verifier) = verifier else {
        return unavailable(request_id, "configuration");
    };
    let identity = match verifier.verify(token).await {
        Ok(identity) => identity,
        Err(VerifyError::Invalid) => return unauthorized(request_id, true),
        Err(VerifyError::Unavailable) => return unavailable(request_id, "signing_keys"),
    };

    let query = sqlx::query_as::<_, (Uuid, Option<String>)>(
        "SELECT id, email FROM users WHERE oidc_issuer = $1 AND oidc_subject = $2 AND status = 'ACTIVE'",
    )
    .bind(&identity.iss)
    .bind(&identity.sub)
    .fetch_optional(&pool);
    match tokio::time::timeout(Duration::from_secs(2), query).await {
        Ok(Ok(Some((id, email)))) => {
            ApiResponse::ok(request_id.0, Account { id, email }).into_response()
        }
        Ok(Ok(None)) => ApiResponse::error(
            request_id.0,
            StatusCode::FORBIDDEN,
            "ACCOUNT_ACCESS_DENIED",
            "Account access denied",
        )
        .into_response(),
        _ => unavailable(request_id, "database"),
    }
}

fn unauthorized(request_id: RequestId, invalid: bool) -> Response {
    let challenge = if invalid {
        r#"Bearer error="invalid_token""#
    } else {
        "Bearer"
    };
    let mut response = ApiResponse::error(
        request_id.0,
        StatusCode::UNAUTHORIZED,
        "AUTHENTICATION_REQUIRED",
        "Authentication required",
    )
    .into_response();
    response.headers_mut().insert(
        header::WWW_AUTHENTICATE,
        HeaderValue::from_static(challenge),
    );
    response
}

fn unavailable(request_id: RequestId, category: &'static str) -> Response {
    tracing::warn!(request_id = %request_id.0, category, "authentication unavailable");
    ApiResponse::error(
        request_id.0,
        StatusCode::SERVICE_UNAVAILABLE,
        "AUTHENTICATION_UNAVAILABLE",
        "Authentication unavailable",
    )
    .into_response()
}
