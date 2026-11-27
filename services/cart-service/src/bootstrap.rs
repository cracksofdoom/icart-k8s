use crate::{cart, config::Config, health};
use anyhow::Context;
use axum::{Router, extract::DefaultBodyLimit};
use deadpool_redis::{Config as RedisConfig, Pool, Runtime};
use std::{sync::Arc, time::Duration};
use tower_http::{timeout::TimeoutLayer, trace::TraceLayer};

#[derive(Clone)]
pub struct AppState {
    pub redis: Pool,
    pub jwt_secret: Arc<str>,
}

pub async fn serve(config: Config) -> anyhow::Result<()> {
    let redis = RedisConfig::from_url(config.redis_url)
        .create_pool(Some(Runtime::Tokio1))
        .context("cannot create Redis pool")?;
    let state = AppState {
        redis,
        jwt_secret: Arc::from(config.jwt_secret),
    };
    let app = Router::new()
        .merge(cart::routes::router())
        .merge(health::routes::router())
        .with_state(state)
        .layer(DefaultBodyLimit::max(16 * 1024))
        .layer(TimeoutLayer::new(Duration::from_secs(10)))
        .layer(TraceLayer::new_for_http());
    let listener = tokio::net::TcpListener::bind(config.bind_addr)
        .await
        .context("cannot bind cart listener")?;
    tracing::info!(address = %config.bind_addr, "cart service listening");
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .context("cart server failed")
}
