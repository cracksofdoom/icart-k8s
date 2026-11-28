use super::controller;
use crate::bootstrap::App;
use axum::{Router, routing::get};
use std::sync::Arc;

pub fn routes() -> Router<Arc<App>> {
    Router::new()
        .route("/healthz", get(controller::live))
        .route("/readyz", get(controller::ready))
}
