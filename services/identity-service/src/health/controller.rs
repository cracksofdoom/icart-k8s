use crate::bootstrap::AppState;
use axum::{Json, extract::State};
use rust_common::{error::AppError, response::Success};
use serde::Serialize;

#[derive(Serialize)]
pub struct Health {
    status: &'static str,
}

pub async fn live() -> Json<Success<Health>> {
    Json(Success {
        data: Health { status: "ok" },
    })
}

pub async fn ready(State(state): State<AppState>) -> Result<Json<Success<Health>>, AppError> {
    sqlx::query("SELECT 1")
        .execute(&state.pool)
        .await
        .map_err(|_| AppError::Unavailable)?;
    Ok(Json(Success {
        data: Health { status: "ready" },
    }))
}
