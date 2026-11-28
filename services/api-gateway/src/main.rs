mod bootstrap;
mod config;
mod health;
mod http;
mod proxy;
mod ratelimit;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    bootstrap::run().await
}
