use super::service;
use crate::{
    bootstrap::App,
    http::{failure, request_id_of},
};
use axum::{
    extract::{ConnectInfo, Request, State},
    http::StatusCode,
    middleware::Next,
    response::Response,
};
use std::{net::SocketAddr, sync::Arc};

pub async fn middleware(
    State(app): State<Arc<App>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    req: Request,
    next: Next,
) -> Response {
    let host = peer.ip().to_string();
    if !service::allow(&app.redis, &host, req.uri().path()).await {
        return failure(
            StatusCode::TOO_MANY_REQUESTS,
            "RATE_LIMITED",
            "rate limit exceeded",
            &request_id_of(&req),
        );
    }
    next.run(req).await
}
