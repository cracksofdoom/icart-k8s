use crate::{config::Config, health, order};
use anyhow::{Result, bail};
use axum::Router;
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::{env, sync::Arc, time::Duration};
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[derive(Clone)]
pub struct App {
    pub db: PgPool,
    pub jwt_secret: String,
    pub internal_token: String,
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
    let db = PgPoolOptions::new()
        .max_connections(5)
        .connect(&config.database_url)
        .await?;
    if env::args().nth(1).as_deref() == Some("--migrate") {
        sqlx::raw_sql(include_str!("../migrations/000001_init.up.sql"))
            .execute(&db)
            .await?;
        return Ok(());
    }
    let app = Arc::new(App {
        db: db.clone(),
        jwt_secret: config.jwt_secret,
        internal_token: config.internal_token.clone(),
    });
    let router = Router::new()
        .merge(health::routes::routes())
        .merge(order::routes::routes())
        .with_state(app);
    let worker = order::workers::Worker::new(
        db,
        &config.kafka_brokers,
        &config.inventory_url,
        &config.payment_url,
        &config.internal_token,
    )?;
    tokio::spawn(worker.clone().saga_loop());
    tokio::spawn(worker.clone().relay_loop());
    tokio::spawn(worker.catalog_loop());
    let bind = if config.bind_addr.starts_with(':') {
        format!("0.0.0.0{}", config.bind_addr)
    } else {
        config.bind_addr
    };
    let listener = TcpListener::bind(&bind).await?;
    tracing::info!(address=%bind,"order listening");
    axum::serve(listener, router)
        .with_graceful_shutdown(async {
            let _ = tokio::signal::ctrl_c().await;
        })
        .await?;
    Ok(())
}

async fn healthcheck() -> Result<()> {
    let response = reqwest::Client::builder()
        .timeout(Duration::from_secs(2))
        .build()?
        .get("http://127.0.0.1:3005/readyz")
        .send()
        .await?;
    if !response.status().is_success() {
        bail!("not ready");
    }
    Ok(())
}
