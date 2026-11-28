use anyhow::{Result, bail};
use rdkafka::{
    ClientConfig,
    producer::{FutureProducer, FutureRecord},
};
use serde_json::Value;
use sqlx::{PgPool, Row};
use std::time::Duration;
use uuid::Uuid;
pub struct Relay {
    pool: PgPool,
    producer: FutureProducer,
}
impl Relay {
    pub fn new(pool: PgPool, brokers: &str) -> Result<Self> {
        Ok(Self {
            pool,
            producer: ClientConfig::new()
                .set("bootstrap.servers", brokers)
                .set("acks", "all")
                .create()?,
        })
    }
    pub async fn run(self) {
        let mut interval = tokio::time::interval(Duration::from_secs(1));
        loop {
            interval.tick().await;
            if let Err(error) = self.one().await {
                tracing::error!(%error,"catalog outbox relay failed");
            }
        }
    }
    async fn one(&self) -> Result<()> {
        let mut tx = self.pool.begin().await?;
        let row=sqlx::query("SELECT id,aggregate_id,event_type,payload FROM outbox WHERE published_at IS NULL ORDER BY created_at FOR UPDATE SKIP LOCKED LIMIT 1").fetch_optional(&mut *tx).await?;
        let Some(row) = row else { return Ok(()) };
        let id: Uuid = row.get("id");
        let aggregate: Uuid = row.get("aggregate_id");
        let event_type: String = row.get("event_type");
        let payload: Value = row.get("payload");
        let parts: Vec<_> = event_type.split('.').collect();
        if parts.len() != 4 || parts[3] != "v1" {
            bail!("invalid catalog event type")
        }
        let topic = parts[..3].join("-").replace('_', "-");
        let key = aggregate.to_string();
        let bytes = serde_json::to_vec(&payload)?;
        self.producer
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
        Ok(())
    }
}
