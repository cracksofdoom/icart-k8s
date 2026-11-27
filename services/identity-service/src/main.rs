mod auth;
mod bootstrap;
mod config;
mod health;
mod http;
mod migration;

use anyhow::Context;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();

    let config = config::Config::from_env()?;
    if std::env::args().any(|arg| arg == "--migrate") {
        let pool = bootstrap::pool(&config).await?;
        migration::up(&pool)
            .await
            .context("identity migration failed")?;
        tracing::info!("identity migration complete");
        return Ok(());
    }

    bootstrap::serve(config).await
}
