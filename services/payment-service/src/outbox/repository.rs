use rust_common::event::EventEnvelope;
use serde_json::json;
use sqlx::{Postgres, Transaction};
use time::{OffsetDateTime, format_description::well_known::Rfc3339};
use uuid::Uuid;

pub async fn insert(
    tx: &mut Transaction<'_, Postgres>,
    payment_id: Uuid,
    order_id: Uuid,
    event_type: &str,
    data: serde_json::Value,
) -> Result<(), sqlx::Error> {
    let occurred_at = OffsetDateTime::now_utc()
        .format(&Rfc3339)
        .map_err(|error| sqlx::Error::Protocol(error.to_string()))?;
    let event = EventEnvelope {
        event_id: Uuid::now_v7(),
        event_type: event_type.to_owned(),
        occurred_at,
        producer: "payment-service".to_owned(),
        correlation_id: order_id,
        trace_context: None,
        data,
    };
    let payload =
        serde_json::to_value(&event).map_err(|error| sqlx::Error::Protocol(error.to_string()))?;
    sqlx::query(
        "INSERT INTO outbox(id,aggregate_id,event_type,payload,headers) VALUES($1,$2,$3,$4,$5)",
    )
    .bind(event.event_id)
    .bind(payment_id)
    .bind(event_type)
    .bind(payload)
    .bind(json!({}))
    .execute(&mut **tx)
    .await?;
    Ok(())
}
