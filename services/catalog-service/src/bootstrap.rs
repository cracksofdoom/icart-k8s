use crate::{category, config::Config, health, migration, outbox, product};
use anyhow::Context;
use axum::{Router, extract::DefaultBodyLimit};
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::{sync::Arc, time::Duration};
use tower_http::{timeout::TimeoutLayer, trace::TraceLayer};
#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub redis: redis::Client,
    pub jwt_secret: Arc<str>,
}
pub async fn run(config: Config) -> anyhow::Result<()> {
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&config.database_url)
        .await
        .context("database unavailable")?;
    if std::env::args().nth(1).as_deref() == Some("--migrate") {
        return migration::up(&pool).await.map_err(Into::into);
    }
    let redis = redis::Client::open(format!("redis://{}/", config.redis_addr))?;
    let state = AppState {
        pool: pool.clone(),
        redis,
        jwt_secret: Arc::from(config.jwt_secret),
    };
    let relay = outbox::relay::Relay::new(pool, &config.kafka_brokers)?;
    tokio::spawn(relay.run());
    let app = Router::new()
        .merge(product::routes::router())
        .merge(category::routes::router())
        .merge(health::routes::router())
        .with_state(state)
        .layer(DefaultBodyLimit::max(64 * 1024))
        .layer(TimeoutLayer::with_status_code(
            axum::http::StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(10),
        ))
        .layer(TraceLayer::new_for_http());
    let listener = tokio::net::TcpListener::bind(config.bind_addr).await?;
    tracing::info!(address=%config.bind_addr,"catalog listening");
    axum::serve(listener, app)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}
pub async fn healthcheck() -> anyhow::Result<()> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut stream = tokio::net::TcpStream::connect("127.0.0.1:3004").await?;
    stream
        .write_all(b"GET /readyz HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n")
        .await?;
    let mut result = Vec::new();
    tokio::time::timeout(Duration::from_secs(2), stream.read_to_end(&mut result)).await??;
    if !result.starts_with(b"HTTP/1.1 200") {
        anyhow::bail!("catalog not ready")
    }
    Ok(())
}
