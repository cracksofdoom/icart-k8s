use crate::{
    bootstrap::App,
    http::{RequestId, failure},
};
use api_gateway_domain::route;
use axum::{
    Extension,
    extract::{ConnectInfo, Request, State},
    http::StatusCode,
    response::Response,
};
use std::{net::SocketAddr, sync::Arc};

pub async fn forward(
    State(app): State<Arc<App>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    Extension(RequestId(id)): Extension<RequestId>,
    req: Request,
) -> Response {
    let path = req.uri().path().to_owned();
    let Some(upstream) = route(&path) else {
        return failure(StatusCode::NOT_FOUND, "NOT_FOUND", "route not found", &id);
    };
    match app.proxy.forward(upstream, req, peer.ip(), &id).await {
        Ok(response) => response,
        Err(error) => {
            tracing::error!(%path,request_id=%id,%error,"upstream request failed");
            failure(
                StatusCode::SERVICE_UNAVAILABLE,
                "UPSTREAM_UNAVAILABLE",
                "upstream service unavailable",
                &id,
            )
        }
    }
}
