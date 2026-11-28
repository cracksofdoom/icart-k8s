use crate::{
    config::Config,
    health,
    http::{auth, cors, request_id},
    proxy::{self, service::Proxy},
    ratelimit::{self, repository::Redis},
};
use anyhow::{Result, bail};
use api_gateway_domain::{BODY_LIMIT_BYTES, REQUEST_TIMEOUT};
use axum::{
    Router,
    http::StatusCode,
    middleware::{from_fn, from_fn_with_state},
};
use std::{env, net::SocketAddr, sync::Arc, time::Duration};
use tokio::net::TcpListener;
use tower_http::{
    catch_panic::CatchPanicLayer, limit::RequestBodyLimitLayer, timeout::TimeoutLayer,
};
use tracing_subscriber::EnvFilter;

pub struct App {
    pub jwt_secret: Vec<u8>,
    pub allowed_origin: String,
    pub redis: Redis,
    pub proxy: Proxy,
}

pub async fn run() -> Result<()> {
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();
    if env::args().nth(1).as_deref() == Some("--healthcheck") {
        return healthcheck().await;
    }
    let config = Config::from_env()?;
    let app = Arc::new(App {
        jwt_secret: config.jwt_secret.into_bytes(),
        allowed_origin: config.allowed_origin,
        redis: Redis::new(&config.redis_addr)?,
        proxy: Proxy::new(config.upstreams)?,
    });

    // Layers run outermost first: request id, panic recovery, timeout, CORS,
    // body limit, rate limit, auth. Axum applies the last added layer first.
    let router = Router::new()
        .merge(health::routes::routes())
        .merge(proxy::routes::routes())
        .layer(from_fn_with_state(app.clone(), auth::middleware))
        .layer(from_fn_with_state(
            app.clone(),
            ratelimit::middleware::middleware,
        ))
        .layer(RequestBodyLimitLayer::new(BODY_LIMIT_BYTES))
        .layer(from_fn_with_state(app.clone(), cors::middleware))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::GATEWAY_TIMEOUT,
            REQUEST_TIMEOUT,
        ))
        .layer(CatchPanicLayer::new())
        .layer(from_fn(request_id::middleware))
        .with_state(app);

    let bind = if config.bind_addr.starts_with(':') {
        format!("0.0.0.0{}", config.bind_addr)
    } else {
        config.bind_addr
    };
    let listener = TcpListener::bind(&bind).await?;
    tracing::info!(address=%bind,"gateway listening");
    axum::serve(
        listener,
        router.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(shutdown_signal())
    .await?;
    Ok(())
}

async fn healthcheck() -> Result<()> {
    let response = reqwest::Client::builder()
        .timeout(Duration::from_secs(2))
        .build()?
        .get("http://127.0.0.1:3000/readyz")
        .send()
        .await?;
    if !response.status().is_success() {
        bail!("not ready");
    }
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut signal) =
            tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        {
            signal.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();
    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
}
