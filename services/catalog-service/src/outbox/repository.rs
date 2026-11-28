use rust_common::event::EventEnvelope;
use serde_json::Value;
use sqlx::{Postgres, Transaction};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use uuid::Uuid;
pub async fn insert(
    tx: &mut Transaction<'_, Postgres>,
    product_id: Uuid,
    event_type: &str,
    data: Value,
) -> Result<(), sqlx::Error> {
    let envelope = EventEnvelope {
        event_id: Uuid::now_v7(),
        event_type: event_type.into(),
        occurred_at: OffsetDateTime::now_utc()
            .format(&Rfc3339)
            .map_err(|e| sqlx::Error::Protocol(e.to_string()))?,
        producer: "catalog-service".into(),
        correlation_id: product_id,
        trace_context: None,
        data,
    };
    let payload =
        serde_json::to_value(&envelope).map_err(|e| sqlx::Error::Protocol(e.to_string()))?;
    sqlx::query("INSERT INTO outbox(id,aggregate_id,event_type,payload) VALUES($1,$2,$3,$4)")
        .bind(envelope.event_id)
        .bind(product_id)
        .bind(event_type)
        .bind(payload)
        .execute(&mut **tx)
        .await?;
    Ok(())
}
