use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

use crate::error::AppError;

#[derive(Serialize)]
pub struct Success<T: Serialize> {
    pub data: T,
}

#[derive(Serialize)]
pub struct ErrorBody {
    pub code: &'static str,
    pub message: &'static str,
    pub request_id: Option<String>,
    pub details: Option<serde_json::Value>,
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let status: StatusCode = self.status();
        let body = ErrorBody {
            code: self.code(),
            message: self.code(),
            request_id: None,
            details: None,
        };
        (status, Json(body)).into_response()
    }
}
