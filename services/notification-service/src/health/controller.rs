use crate::bootstrap::App;
use axum::{extract::State, http::StatusCode};
use std::sync::Arc;

pub async fn live() -> StatusCode {
    StatusCode::OK
}

pub async fn ready(State(app): State<Arc<App>>) -> Result<StatusCode, (StatusCode, &'static str)> {
    sqlx::query("SELECT 1")
        .execute(&app.db)
        .await
        .map_err(|_| (StatusCode::SERVICE_UNAVAILABLE, "database unavailable"))?;
    Ok(StatusCode::OK)
}
