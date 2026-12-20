use std::sync::Arc;

use axum::{
    Extension, Json,
    extract::rejection::JsonRejection,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};

use super::{RequestId, response::ApiResponse};
use crate::{
    oidc::Verifier,
    session::{SessionError, SessionProvider},
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Login {
    code: String,
    code_verifier: String,
    nonce: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Refresh {
    refresh_token: String,
}

#[derive(Serialize)]
struct Revoked {
    revoked: bool,
}

fn pkce_value(value: &str) -> bool {
    (43..=128).contains(&value.len())
        && value
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"-._~".contains(&c))
}

fn bounded(value: &str, max: usize) -> bool {
    !value.is_empty() && value.len() <= max && !value.chars().any(char::is_control)
}

pub(super) async fn login(
    Extension(id): Extension<RequestId>,
    Extension(provider): Extension<Option<Arc<SessionProvider>>>,
    Extension(verifier): Extension<Option<Arc<Verifier>>>,
    body: Result<Json<Login>, JsonRejection>,
) -> Response {
    let Ok(Json(body)) = body else {
        return bad_request(id);
    };
    if !bounded(&body.code, 8192) || !pkce_value(&body.code_verifier) || !pkce_value(&body.nonce) {
        return bad_request(id);
    }
    let (Some(provider), Some(verifier)) = (provider, verifier) else {
        return unavailable(id);
    };
    match provider
        .login(&verifier, &body.code, &body.code_verifier, &body.nonce)
        .await
    {
        Ok(tokens) => ApiResponse::ok(id.0, tokens).into_response(),
        Err(error) => session_error(id, error),
    }
}

pub(super) async fn refresh(
    Extension(id): Extension<RequestId>,
    Extension(provider): Extension<Option<Arc<SessionProvider>>>,
    Extension(verifier): Extension<Option<Arc<Verifier>>>,
    body: Result<Json<Refresh>, JsonRejection>,
) -> Response {
    let Ok(Json(body)) = body else {
        return bad_request(id);
    };
    if !bounded(&body.refresh_token, 16384) {
        return bad_request(id);
    }
    let (Some(provider), Some(verifier)) = (provider, verifier) else {
        return unavailable(id);
    };
    match provider.refresh(&verifier, &body.refresh_token).await {
        Ok(tokens) => ApiResponse::ok(id.0, tokens).into_response(),
        Err(error) => session_error(id, error),
    }
}

pub(super) async fn logout(
    Extension(id): Extension<RequestId>,
    Extension(provider): Extension<Option<Arc<SessionProvider>>>,
    body: Result<Json<Refresh>, JsonRejection>,
) -> Response {
    let Ok(Json(body)) = body else {
        return bad_request(id);
    };
    if !bounded(&body.refresh_token, 16384) {
        return bad_request(id);
    }
    let Some(provider) = provider else {
        return unavailable(id);
    };
    match provider.revoke(&body.refresh_token).await {
        Ok(()) => ApiResponse::ok(id.0, Revoked { revoked: true }).into_response(),
        Err(error) => session_error(id, error),
    }
}

fn bad_request(id: RequestId) -> Response {
    ApiResponse::error(
        id.0,
        StatusCode::BAD_REQUEST,
        "INVALID_REQUEST",
        "Invalid request",
    )
    .into_response()
}

fn unavailable(id: RequestId) -> Response {
    ApiResponse::error(
        id.0,
        StatusCode::SERVICE_UNAVAILABLE,
        "AUTHENTICATION_UNAVAILABLE",
        "Authentication unavailable",
    )
    .into_response()
}

fn session_error(id: RequestId, error: SessionError) -> Response {
    match error {
        SessionError::Invalid => ApiResponse::error(
            id.0,
            StatusCode::UNAUTHORIZED,
            "INVALID_SESSION",
            "Session is invalid",
        )
        .into_response(),
        SessionError::Unavailable => unavailable(id),
    }
}
