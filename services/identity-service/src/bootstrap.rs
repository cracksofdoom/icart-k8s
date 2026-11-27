use crate::{auth, config::Config, health};
use anyhow::Context;
use axum::{Router, extract::DefaultBodyLimit};
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::{sync::Arc, time::Duration};
use tower_http::{timeout::TimeoutLayer, trace::TraceLayer};

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub jwt_secret: Arc<str>,
}

pub async fn pool(config: &Config) -> anyhow::Result<PgPool> {
    PgPoolOptions::new()
        .max_connections(config.db_max_connections)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&config.database_url)
        .await
        .context("cannot connect to identity database")
}

pub async fn serve(config: Config) -> anyhow::Result<()> {
    let pool = pool(&config).await?;
    let state = AppState {
        pool,
        jwt_secret: Arc::from(config.jwt_secret),
    };
    let app = Router::new()
        .merge(auth::routes::router())
        .merge(health::routes::router())
        .with_state(state)
        .layer(DefaultBodyLimit::max(16 * 1024))
        .layer(TimeoutLayer::new(Duration::from_secs(10)))
        .layer(TraceLayer::new_for_http());
    let listener = tokio::net::TcpListener::bind(config.bind_addr)
        .await
        .context("cannot bind identity listener")?;
    tracing::info!(address = %config.bind_addr, "identity service listening");
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("identity server failed")
}

async fn shutdown_signal() {
    let _ = tokio::signal::ctrl_c().await;
}
