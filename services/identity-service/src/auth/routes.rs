use super::controller;
use crate::bootstrap::AppState;
use axum::{Router, routing::post};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/api/v1/auth/signup", post(controller::signup))
        .route("/api/v1/auth/signin", post(controller::signin))
        .route("/api/v1/auth/refresh", post(controller::refresh))
        .route("/api/v1/auth/logout", post(controller::logout))
}
