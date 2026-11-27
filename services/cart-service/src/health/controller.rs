use crate::bootstrap::AppState;
use axum::{Json, extract::State};
use deadpool_redis::redis;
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
    let mut conn = state.redis.get().await.map_err(|_| AppError::Unavailable)?;
    let pong: String = redis::cmd("PING")
        .query_async(&mut conn)
        .await
        .map_err(|_| AppError::Unavailable)?;
    if pong != "PONG" {
        return Err(AppError::Unavailable);
    }
    Ok(Json(Success {
        data: Health { status: "ready" },
    }))
}
