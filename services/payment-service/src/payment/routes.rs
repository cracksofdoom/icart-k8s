use super::controller;
use crate::bootstrap::AppState;
use axum::{
    Router,
    routing::{get, post},
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/payments/intents", post(controller::charge))
        .route("/api/v1/payments/{id}", get(controller::get))
        .route("/api/v1/payments/{id}/refund", post(controller::refund))
}
