use anyhow::{Context, Result, bail};
use rdkafka::{
    ClientConfig,
    producer::{FutureProducer, FutureRecord},
};
use serde_json::Value;
use sqlx::{PgPool, Row, postgres::PgPoolOptions};
use std::{env, time::Duration};
use uuid::Uuid;

fn topic(event_type: &str) -> Result<String> {
    let parts: Vec<_> = event_type.split('.').collect();
    if parts.len() != 4 || parts[3] != "v1" || parts[..3].iter().any(|part| part.is_empty()) {
        bail!("invalid event type: {event_type}");
    }
    Ok(parts[..3].join("-").replace('_', "-"))
}

async fn relay_one(pool: &PgPool, producer: &FutureProducer) -> Result<bool> {
    let mut tx = pool.begin().await?;
    let row = sqlx::query("SELECT id,aggregate_id,event_type,payload FROM outbox WHERE published_at IS NULL ORDER BY created_at FOR UPDATE SKIP LOCKED LIMIT 1")
        .fetch_optional(&mut *tx).await?;
    let Some(row) = row else { return Ok(false) };
    let id: Uuid = row.get("id");
    let aggregate_id: Uuid = row.get("aggregate_id");
    let event_type: String = row.get("event_type");
    let payload: Value = row.get("payload");
    let topic = topic(&event_type)?;
    let key = aggregate_id.to_string();
    let bytes = serde_json::to_vec(&payload)?;
    producer
        .send(
            FutureRecord::to(&topic).key(&key).payload(&bytes),
            Duration::from_secs(5),
        )
        .await
        .map_err(|(error, _)| error)?;
    sqlx::query("UPDATE outbox SET published_at=now(),updated_at=now() WHERE id=$1")
        .bind(id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    Ok(true)
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .json()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();
    let database_url = env::var("DATABASE_URL").context("DATABASE_URL is required")?;
    let brokers = env::var("KAFKA_BROKERS").context("KAFKA_BROKERS is required")?;
    if brokers.trim().is_empty() {
        bail!("KAFKA_BROKERS is required");
    }
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .context("database unavailable")?;
    let producer: FutureProducer = ClientConfig::new()
        .set("bootstrap.servers", brokers.trim())
        .set("acks", "all")
        .create()
        .context("kafka client failed")?;
    tracing::info!("outbox relay started");
    let mut interval = tokio::time::interval(Duration::from_secs(1));
    loop {
        tokio::select! {
            _ = tokio::signal::ctrl_c() => break,
            _ = interval.tick() => {
                if let Err(error) = relay_one(&pool, &producer).await {
                    tracing::error!(%error, "outbox relay failed");
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::topic;
    #[test]
    fn maps_event_type_to_topic() {
        assert_eq!(
            topic("inventory.stock.reserved.v1").unwrap(),
            "inventory-stock-reserved"
        );
        assert!(topic("inventory.stock.reserved.v2").is_err());
        assert!(topic("inventory..reserved.v1").is_err());
    }
}
