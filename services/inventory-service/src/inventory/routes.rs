use super::controller;
use crate::bootstrap::AppState;
use axum::{
    Router,
    routing::{get, post},
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/inventory/stock", post(controller::set_stock))
        .route("/api/v1/inventory/stock/{id}", get(controller::stock))
        .route("/api/v1/inventory/reservations", post(controller::reserve))
        .route(
            "/api/v1/inventory/reservations/{id}/release",
            post(controller::release),
        )
        .route(
            "/api/v1/inventory/reservations/{id}/commit",
            post(controller::commit),
        )
}
