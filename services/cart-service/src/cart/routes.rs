use super::controller;
use crate::bootstrap::AppState;
use axum::{
    Router,
    routing::{get, post, put},
};

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/api/v1/cart",
            get(controller::get).delete(controller::clear),
        )
        .route("/api/v1/cart/items", post(controller::add))
        .route(
            "/api/v1/cart/items/{id}",
            put(controller::set).delete(controller::remove),
        )
        .route("/api/v1/cart/merge", post(controller::merge))
}
