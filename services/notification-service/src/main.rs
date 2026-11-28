mod bootstrap;
mod config;
mod health;
mod notification;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    bootstrap::run().await
}
