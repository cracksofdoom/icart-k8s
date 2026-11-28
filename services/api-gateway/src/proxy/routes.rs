use super::controller;
use crate::bootstrap::App;
use axum::Router;
use std::sync::Arc;

/// Every path not handled locally goes to the proxy, which decides the
/// owning upstream from the path.
pub fn routes() -> Router<Arc<App>> {
    Router::new().fallback(controller::forward)
}
