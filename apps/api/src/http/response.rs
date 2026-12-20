use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use chrono::{SecondsFormat, Utc};
use serde::Serialize;
use uuid::Uuid;

pub(super) struct ApiResponse<T>(StatusCode, Envelope<T>);

#[derive(Serialize)]
#[serde(untagged)]
enum Envelope<T> {
    Success {
        success: bool,
        data: T,
        meta: SuccessMeta,
    },
    Error {
        success: bool,
        error: ErrorBody,
        meta: ErrorMeta,
    },
}

#[derive(Serialize)]
struct SuccessMeta {
    request_id: Uuid,
    timestamp: String,
}

#[derive(Serialize)]
struct ErrorMeta {
    request_id: Uuid,
}

#[derive(Serialize)]
struct ErrorBody {
    code: &'static str,
    message: &'static str,
    details: [(); 0],
}

impl<T: Serialize> ApiResponse<T> {
    pub(super) fn ok(request_id: Uuid, data: T) -> Self {
        Self(
            StatusCode::OK,
            Envelope::Success {
                success: true,
                data,
                meta: SuccessMeta {
                    request_id,
                    timestamp: Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true),
                },
            },
        )
    }
}

impl ApiResponse<()> {
    pub(super) fn error(
        request_id: Uuid,
        status: StatusCode,
        code: &'static str,
        message: &'static str,
    ) -> Self {
        Self(
            status,
            Envelope::Error {
                success: false,
                error: ErrorBody {
                    code,
                    message,
                    details: [],
                },
                meta: ErrorMeta { request_id },
            },
        )
    }
}

impl<T: Serialize> IntoResponse for ApiResponse<T> {
    fn into_response(self) -> Response {
        (self.0, Json(self.1)).into_response()
    }
}
