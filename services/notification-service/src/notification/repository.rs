use notification_service_domain::{Channel, DeliveryStatus};
use serde_json::Value;
use sqlx::{PgPool, Row};
use uuid::Uuid;

pub async fn status(
    db: &PgPool,
    event_id: Uuid,
    channel: Channel,
) -> Result<Option<String>, sqlx::Error> {
    let row = sqlx::query("SELECT status FROM deliveries WHERE event_id=$1 AND channel=$2")
        .bind(event_id)
        .bind(channel.as_str())
        .fetch_optional(db)
        .await?;
    Ok(row.map(|r| r.get("status")))
}

pub async fn mark_skipped(
    db: &PgPool,
    event_id: Uuid,
    event_type: &str,
    channel: Channel,
    attempt: i32,
    payload: &Value,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO deliveries(event_id,event_type,channel,status,attempt_count,payload) VALUES($1,$2,$3,$4,$5,$6) ON CONFLICT(event_id,channel) DO NOTHING")
        .bind(event_id).bind(event_type).bind(channel.as_str()).bind(DeliveryStatus::Skipped.as_str()).bind(attempt).bind(payload).execute(db).await?;
    Ok(())
}

pub async fn mark_sent(
    db: &PgPool,
    event_id: Uuid,
    event_type: &str,
    channel: Channel,
    attempt: i32,
    payload: &Value,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO deliveries(event_id,event_type,channel,status,attempt_count,payload) VALUES($1,$2,$3,$4,$5,$6) ON CONFLICT(event_id,channel) DO UPDATE SET status=$4,attempt_count=$5,updated_at=now()")
        .bind(event_id).bind(event_type).bind(channel.as_str()).bind(DeliveryStatus::Sent.as_str()).bind(attempt).bind(payload).execute(db).await?;
    Ok(())
}
