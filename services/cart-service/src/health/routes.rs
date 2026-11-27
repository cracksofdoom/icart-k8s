use super::controller;
use crate::bootstrap::AppState;
use axum::{Router, routing::get};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/healthz", get(controller::live))
        .route("/readyz", get(controller::ready))
}
