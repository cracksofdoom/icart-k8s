use crate::{
    config::Config,
    health,
    notification::{consumer, sender::Sender},
};
use anyhow::{Result, bail};
use axum::Router;
use notification_service_domain::{CONSUMER_GROUP, TOPICS};
use rdkafka::{
    ClientConfig,
    consumer::{Consumer, StreamConsumer},
    producer::FutureProducer,
};
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::{env, sync::Arc, time::Duration};
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[derive(Clone)]
pub struct App {
    pub db: PgPool,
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

    let kafka: StreamConsumer = ClientConfig::new()
        .set("bootstrap.servers", &config.kafka_brokers)
        .set("group.id", CONSUMER_GROUP)
        .set("enable.auto.commit", "false")
        .set("auto.offset.reset", "earliest")
        .create()?;
    kafka.subscribe(&TOPICS)?;
    let producer: FutureProducer = ClientConfig::new()
        .set("bootstrap.servers", &config.kafka_brokers)
        .set("acks", "all")
        .create()?;
    let sender = Sender::new(config.smtp, config.sms)?;
    let worker = tokio::spawn(consumer::run(kafka, producer, db.clone(), sender));

    let router = Router::new()
        .merge(health::routes::routes())
        .with_state(Arc::new(App { db }));
    let bind = if config.bind_addr.starts_with(':') {
        format!("0.0.0.0{}", config.bind_addr)
    } else {
        config.bind_addr
    };
    let listener = TcpListener::bind(&bind).await?;
    tracing::info!(address=%bind,"notification listening");
    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    worker.abort();
    Ok(())
}

async fn healthcheck() -> Result<()> {
    let response = reqwest::Client::builder()
        .timeout(Duration::from_secs(2))
        .build()?
        .get("http://127.0.0.1:3007/readyz")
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
