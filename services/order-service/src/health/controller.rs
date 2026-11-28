use crate::{
    bootstrap::App,
    http::{HttpError, fail},
};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use std::sync::Arc;

pub async fn live() -> Json<serde_json::Value> {
    Json(serde_json::json!({"data":{"status":"ok"}}))
}

pub async fn ready(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, HttpError> {
    sqlx::query("SELECT 1")
        .execute(&app.db)
        .await
        .map_err(|_| {
            fail(
                StatusCode::SERVICE_UNAVAILABLE,
                "UNAVAILABLE",
                "database unavailable",
                &headers,
            )
        })?;
    Ok(Json(serde_json::json!({"data":{"status":"ready"}})))
}
