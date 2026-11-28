use crate::{bootstrap::AppState, http::error::ApiError};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use redis::AsyncCommands;
use rust_common::response::Success;
use serde_json::{Value, json};
pub async fn live() -> Json<Success<Value>> {
    Json(Success {
        data: json!({"status":"ok"}),
    })
}
pub async fn ready(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Success<Value>>, ApiError> {
    sqlx::query("SELECT 1")
        .execute(&state.pool)
        .await
        .map_err(|_| {
            ApiError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "UNAVAILABLE",
                "dependency unavailable",
                &headers,
            )
        })?;
    let mut conn = state
        .redis
        .get_multiplexed_async_connection()
        .await
        .map_err(|_| {
            ApiError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "UNAVAILABLE",
                "dependency unavailable",
                &headers,
            )
        })?;
    let _: String = conn.ping().await.map_err(|_| {
        ApiError::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "UNAVAILABLE",
            "dependency unavailable",
            &headers,
        )
    })?;
    Ok(Json(Success {
        data: json!({"status":"ready"}),
    }))
}
