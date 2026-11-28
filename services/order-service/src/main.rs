mod bootstrap;
mod config;
mod health;
mod http;
mod order;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    bootstrap::run().await
}
