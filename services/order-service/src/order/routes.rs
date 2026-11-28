use super::controller;
use crate::bootstrap::App;
use axum::{
    Router,
    routing::{get, post},
};
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/api/v1/orders", post(controller::create))
        .route("/api/v1/orders/{id}", get(controller::get))
        .route("/internal/v1/replica/products", post(controller::replica))
}
