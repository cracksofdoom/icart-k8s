pub mod auth;
pub mod cors;
pub mod request_id;

use axum::{
    Json,
    extract::Request,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

#[derive(Clone)]
pub struct RequestId(pub String);

#[derive(Serialize)]
struct Failure<'a> {
    code: &'static str,
    message: &'static str,
    request_id: &'a str,
}

pub fn failure(
    status: StatusCode,
    code: &'static str,
    message: &'static str,
    request_id: &str,
) -> Response {
    (
        status,
        Json(Failure {
            code,
            message,
            request_id,
        }),
    )
        .into_response()
}

pub fn request_id_of(req: &Request) -> String {
    req.extensions()
        .get::<RequestId>()
        .map(|id| id.0.clone())
        .unwrap_or_default()
}
