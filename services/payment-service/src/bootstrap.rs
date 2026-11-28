use crate::{config::Config, health, payment};
use anyhow::Context;
use axum::{Router, extract::DefaultBodyLimit, http::StatusCode};
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::{sync::Arc, time::Duration};
use tower_http::{timeout::TimeoutLayer, trace::TraceLayer};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub internal_token: Arc<str>,
    pub provider: payment::provider::MarzPay,
}

pub async fn pool(config: &Config) -> anyhow::Result<PgPool> {
    PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&config.database_url)
        .await
        .context("cannot connect to payment database")
}

pub async fn serve(config: Config) -> anyhow::Result<()> {
    let state = AppState {
        pool: pool(&config).await?,
        internal_token: Arc::from(config.internal_token),
        provider: payment::provider::MarzPay::new(
            config.marzpay_url,
            config.marzpay_key,
            config.marzpay_secret,
        )?,
    };
    let app = Router::new()
        .merge(payment::routes::router())
        .merge(health::routes::router())
        .with_state(state)
        .layer(DefaultBodyLimit::max(16 * 1024))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(30),
        ))
        .layer(TraceLayer::new_for_http());
    let listener = tokio::net::TcpListener::bind(config.bind_addr)
        .await
        .context("cannot bind payment listener")?;
    tracing::info!(address = %config.bind_addr, "payment service listening");
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await
        .context("payment server failed")
}
