use super::repository::{audit, by_id, write_event};
use anyhow::{Context, Result, bail};
use order_service_domain::{OrderState, event_topic, valid_total};
use rdkafka::{
    ClientConfig, Message,
    consumer::{CommitMode, Consumer, StreamConsumer},
    producer::{FutureProducer, FutureRecord},
};
use serde::Deserialize;
use serde_json::{Value, json};
use sqlx::{PgPool, Row};
use std::{sync::Arc, time::Duration};
use time::OffsetDateTime;
use uuid::Uuid;

#[derive(Clone)]
pub struct Worker {
    db: PgPool,
    producer: FutureProducer,
    consumer: Arc<StreamConsumer>,
    http: reqwest::Client,
    inventory: String,
    payment: String,
    token: String,
}
struct Job {
    id: Uuid,
    state: OrderState,
    total: i64,
    currency: String,
    payment_id: Uuid,
    phone: String,
}
#[derive(Deserialize)]
struct Catalog {
    event_id: Uuid,
    event_type: String,
    #[serde(with = "time::serde::rfc3339")]
    occurred_at: OffsetDateTime,
    data: CatalogData,
}
#[derive(Deserialize)]
struct CatalogData {
    product_id: Uuid,
    name: String,
    price_minor: i64,
    currency: String,
}
impl Worker {
    pub fn new(
        db: PgPool,
        brokers: &str,
        inventory: &str,
        payment: &str,
        token: &str,
    ) -> Result<Self> {
        let producer = ClientConfig::new()
            .set("bootstrap.servers", brokers)
            .set("acks", "all")
            .create()?;
        let consumer: StreamConsumer = ClientConfig::new()
            .set("bootstrap.servers", brokers)
            .set("group.id", "icart-order-catalog-v1")
            .set("enable.auto.commit", "false")
            .set("auto.offset.reset", "earliest")
            .create()?;
        consumer.subscribe(&[
            "catalog-product-created",
            "catalog-product-updated",
            "catalog.product.created",
            "catalog.product.updated",
        ])?;
        Ok(Self {
            db,
            producer,
            consumer: Arc::new(consumer),
            http: reqwest::Client::builder()
                .timeout(Duration::from_secs(5))
                .build()?,
            inventory: inventory.trim_end_matches('/').into(),
            payment: payment.trim_end_matches('/').into(),
            token: token.into(),
        })
    }
    pub async fn catalog_loop(self) {
        loop {
            match self.consumer.recv().await {
                Ok(message) => {
                    if let Some(payload) = message.payload() {
                        loop {
                            match self.apply_catalog(payload).await {
                                Ok(()) => break,
                                Err(error) => {
                                    tracing::error!(%error,"catalog event failed");
                                    tokio::time::sleep(Duration::from_secs(1)).await;
                                }
                            }
                        }
                    }
                    if let Err(error) = self.consumer.commit_message(&message, CommitMode::Sync) {
                        tracing::error!(%error,"catalog offset commit failed");
                    }
                }
                Err(error) => {
                    tracing::error!(%error,"catalog fetch failed");
                    tokio::time::sleep(Duration::from_secs(1)).await;
                }
            }
        }
    }
    async fn apply_catalog(&self, payload: &[u8]) -> Result<()> {
        let event: Catalog = serde_json::from_slice(payload)?;
        if event.event_id.is_nil()
            || event.data.product_id.is_nil()
            || event.data.name.is_empty()
            || event.data.price_minor < 0
            || event.data.currency.len() != 3
            || !matches!(
                event.event_type.as_str(),
                "catalog.product.created.v1" | "catalog.product.updated.v1"
            )
        {
            bail!("invalid catalog event")
        }
        let mut tx = self.db.begin().await?;
        let inserted=sqlx::query("INSERT INTO processed_messages(event_id) VALUES($1) ON CONFLICT DO NOTHING RETURNING event_id").bind(event.event_id).fetch_optional(&mut *tx).await?;
        if inserted.is_none() {
            return Ok(());
        }
        sqlx::query("INSERT INTO product_replica(product_id,name,price_minor,currency,last_event_at) VALUES($1,$2,$3,$4,$5) ON CONFLICT(product_id) DO UPDATE SET name=EXCLUDED.name,price_minor=EXCLUDED.price_minor,currency=EXCLUDED.currency,last_event_at=EXCLUDED.last_event_at,updated_at=now() WHERE product_replica.last_event_at IS NULL OR product_replica.last_event_at <= EXCLUDED.last_event_at")
            .bind(event.data.product_id).bind(event.data.name).bind(event.data.price_minor).bind(event.data.currency.to_uppercase()).bind(event.occurred_at).execute(&mut *tx).await?;
        tx.commit().await?;
        Ok(())
    }
    pub async fn relay_loop(self) {
        let mut interval = tokio::time::interval(Duration::from_secs(1));
        loop {
            interval.tick().await;
            if let Err(error) = self.relay_one().await {
                tracing::error!(%error,"outbox relay failed");
            }
        }
    }
    async fn relay_one(&self) -> Result<()> {
        let mut tx = self.db.begin().await?;
        let row=sqlx::query("SELECT id,aggregate_id,event_type,payload FROM outbox WHERE published_at IS NULL ORDER BY created_at FOR UPDATE SKIP LOCKED LIMIT 1").fetch_optional(&mut *tx).await?;
        let Some(row) = row else { return Ok(()) };
        let id: Uuid = row.get("id");
        let aggregate: Uuid = row.get("aggregate_id");
        let event_type: String = row.get("event_type");
        let payload: Value = row.get("payload");
        let topic = event_topic(&event_type).context("invalid event type")?;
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
    pub async fn saga_loop(self) {
        let mut interval = tokio::time::interval(Duration::from_secs(1));
        loop {
            interval.tick().await;
            match self.claim().await {
                Ok(Some(job)) => {
                    let id = job.id;
                    if let Err(error) = self.process(job).await {
                        tracing::error!(%error,%id,"saga step failed");
                        if let Err(error) = self.postpone(id).await {
                            tracing::error!(%error,"saga postpone failed");
                        }
                    }
                }
                Ok(None) => {}
                Err(error) => tracing::error!(%error,"saga claim failed"),
            }
        }
    }
    async fn claim(&self) -> Result<Option<Job>> {
        let row=sqlx::query("UPDATE orders SET processing_until=now()+interval '30 seconds' WHERE id=(SELECT id FROM orders WHERE state IN ('PENDING','STOCK_RESERVED','PAID') AND (processing_until IS NULL OR processing_until<now()) ORDER BY created_at FOR UPDATE SKIP LOCKED LIMIT 1) RETURNING id,state,total_minor,currency,COALESCE(payment_id,'00000000-0000-0000-0000-000000000000'::uuid) AS payment_id,COALESCE(phone,'') AS phone")
            .fetch_optional(&self.db).await?;
        let Some(r) = row else { return Ok(None) };
        let state: String = r.get("state");
        Ok(Some(Job {
            id: r.get("id"),
            state: OrderState::parse(&state).context("unknown order state")?,
            total: r.get("total_minor"),
            currency: r.get("currency"),
            payment_id: r.get("payment_id"),
            phone: r.get("phone"),
        }))
    }
    async fn postpone(&self, id: Uuid) -> Result<()> {
        sqlx::query("UPDATE orders SET processing_until=now()+interval '5 seconds' WHERE id=$1")
            .bind(id)
            .execute(&self.db)
            .await?;
        Ok(())
    }
    async fn transition(
        &self,
        id: Uuid,
        from: OrderState,
        to: OrderState,
        payment_id: Uuid,
    ) -> Result<()> {
        let mut tx = self.db.begin().await?;
        let row=sqlx::query("SELECT state,COALESCE(email,'') AS email,COALESCE(phone,'') AS phone FROM orders WHERE id=$1 FOR UPDATE").bind(id).fetch_one(&mut *tx).await?;
        let current: String = row.get("state");
        if current != from.as_str() {
            bail!("expected {}, got {current}", from.as_str())
        }
        let email: String = row.get("email");
        let phone: String = row.get("phone");
        sqlx::query("UPDATE orders SET state=$2,payment_id=COALESCE($3,payment_id),processing_until=NULL,updated_at=now() WHERE id=$1")
            .bind(id).bind(to.as_str()).bind(if payment_id.is_nil(){None}else{Some(payment_id)}).execute(&mut *tx).await?;
        write_event(
            &mut tx,
            id,
            &to.event_type(),
            json!({"order_id":id,"state":to.as_str(),"email":email,"phone":phone}),
        )
        .await?;
        audit(&mut tx, id, to.as_str()).await?;
        tx.commit().await?;
        Ok(())
    }
    async fn call(
        &self,
        base: &str,
        path: &str,
        key: Option<String>,
        body: Option<Value>,
    ) -> Result<(u16, Value)> {
        let mut request = self
            .http
            .post(format!("{base}{path}"))
            .header("X-Internal-Token", &self.token)
            .header("Content-Type", "application/json");
        if let Some(key) = key {
            request = request.header("Idempotency-Key", key)
        }
        if let Some(body) = body {
            request = request.json(&body)
        }
        let response = request.send().await?;
        let status = response.status().as_u16();
        let data = if (200..300).contains(&status) {
            response.json().await.unwrap_or(Value::Null)
        } else {
            Value::Null
        };
        Ok((status, data))
    }
    async fn process(&self, job: Job) -> Result<()> {
        use OrderState::{Cancelled, Confirmed, Failed, Paid, Pending, StockReserved};
        match job.state {
            Pending => {
                let view = by_id(&self.db, job.id).await?.context("order not found")?;
                let items: Vec<_> = view
                    .items
                    .iter()
                    .map(|i| json!({"product_id":i.product_id,"quantity":i.quantity}))
                    .collect();
                let (status, _) = self
                    .call(
                        &self.inventory,
                        "/api/v1/inventory/reservations",
                        None,
                        Some(json!({"order_id":job.id,"items":items})),
                    )
                    .await?;
                if status == 409 || status == 404 {
                    self.transition(job.id, Pending, Failed, Uuid::nil())
                        .await?
                } else if (200..300).contains(&status) {
                    self.transition(job.id, Pending, StockReserved, Uuid::nil())
                        .await?
                } else {
                    bail!("reserve returned {status}")
                }
            }
            StockReserved => {
                let release = format!("/api/v1/inventory/reservations/{}/release", job.id);
                if job.phone.is_empty() || !valid_total(&job.currency, job.total) {
                    let (status, _) = self.call(&self.inventory, &release, None, None).await?;
                    if !(200..300).contains(&status) {
                        bail!("legacy order stock release returned {status}")
                    }
                    self.transition(job.id, StockReserved, Cancelled, Uuid::nil())
                        .await?;
                    return Ok(());
                }
                let (status,response)=self.call(&self.payment,"/api/v1/payments/intents",Some(format!("order-{}",job.id)),Some(json!({"order_id":job.id,"amount_minor":job.total,"currency":job.currency,"phone":job.phone}))).await?;
                if !(200..300).contains(&status) {
                    bail!("charge returned {status}")
                }
                match response.pointer("/data/status").and_then(Value::as_str) {
                    Some("failed") => {
                        let (status, _) = self.call(&self.inventory, &release, None, None).await?;
                        if !(200..300).contains(&status) {
                            bail!("stock release returned {status}")
                        }
                        self.transition(job.id, StockReserved, Cancelled, Uuid::nil())
                            .await?
                    }
                    Some("pending") => self.postpone(job.id).await?,
                    Some("succeeded") => {
                        let id = response
                            .pointer("/data/id")
                            .and_then(Value::as_str)
                            .context("missing payment id")?
                            .parse::<Uuid>()?;
                        if id.is_nil() {
                            bail!("nil payment id")
                        }
                        self.transition(job.id, StockReserved, Paid, id).await?
                    }
                    _ => bail!("unexpected payment response"),
                }
            }
            Paid => {
                let path = format!("/api/v1/inventory/reservations/{}/commit", job.id);
                let (status, _) = self.call(&self.inventory, &path, None, None).await?;
                if !(200..300).contains(&status) {
                    bail!("stock commit returned {status}")
                }
                self.transition(job.id, Paid, Confirmed, job.payment_id)
                    .await?
            }
            _ => bail!("unknown saga state"),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn catalog_wire_timestamp() {
        let payload = json!({
            "event_id":Uuid::new_v4(),"event_type":"catalog.product.created.v1",
            "occurred_at":"2026-11-28T12:34:56Z",
            "data":{"product_id":Uuid::new_v4(),"name":"Item","price_minor":500,"currency":"UGX"}
        });
        assert!(serde_json::from_value::<Catalog>(payload).is_ok());
    }
}
