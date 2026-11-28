use crate::{
    bootstrap::App,
    http::{RequestId, failure},
};
use axum::{
    Extension, Json,
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use std::sync::Arc;

pub async fn live() -> Json<serde_json::Value> {
    Json(serde_json::json!({"data":{"status":"ok"}}))
}

pub async fn ready(
    State(app): State<Arc<App>>,
    Extension(RequestId(id)): Extension<RequestId>,
) -> Response {
    match app.redis.ping().await {
        Ok(()) => Json(serde_json::json!({"data":{"status":"ready"}})).into_response(),
        Err(_) => failure(
            StatusCode::SERVICE_UNAVAILABLE,
            "UNAVAILABLE",
            "redis unavailable",
            &id,
        ),
    }
}
