use super::controller;
use crate::bootstrap::AppState;
use axum::{Router, routing::get};
pub fn router() -> Router<AppState> {
    Router::new().route(
        "/api/v1/categories",
        get(controller::list).post(controller::create),
    )
}
