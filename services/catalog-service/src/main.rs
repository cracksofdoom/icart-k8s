mod bootstrap;
mod category;
mod config;
mod health;
mod http;
mod migration;
mod outbox;
mod product;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();
    if std::env::args().nth(1).as_deref() == Some("--healthcheck") {
        return bootstrap::healthcheck().await;
    }
    bootstrap::run(config::Config::from_env()?).await
}
