pub mod auth;
pub mod validated_json;

use axum::{
    Json,
    http::{HeaderMap, StatusCode},
};
use serde::Serialize;

#[derive(Serialize)]
pub struct Failure {
    code: &'static str,
    message: &'static str,
    #[serde(skip_serializing_if = "String::is_empty")]
    request_id: String,
}

pub type HttpError = (StatusCode, Json<Failure>);

pub fn fail(
    status: StatusCode,
    code: &'static str,
    message: &'static str,
    headers: &HeaderMap,
) -> HttpError {
    let request_id = headers
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_string();
    (
        status,
        Json(Failure {
            code,
            message,
            request_id,
        }),
    )
}
