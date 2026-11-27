use super::model::PaymentRow;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

pub async fn by_key(pool: &PgPool, key: &str) -> Result<Option<PaymentRow>, sqlx::Error> {
    sqlx::query_as::<_, PaymentRow>("SELECT id,order_id,idempotency_key,request_hash,amount_minor,currency,status FROM payment_intents WHERE idempotency_key=$1")
        .bind(key).fetch_optional(pool).await
}

pub async fn by_id(pool: &PgPool, id: Uuid) -> Result<Option<PaymentRow>, sqlx::Error> {
    sqlx::query_as::<_, PaymentRow>("SELECT id,order_id,idempotency_key,request_hash,amount_minor,currency,status FROM payment_intents WHERE id=$1")
        .bind(id).fetch_optional(pool).await
}

pub async fn create_pending(
    pool: &PgPool,
    id: Uuid,
    order_id: Uuid,
    key: &str,
    hash: &[u8],
    amount_minor: i64,
    currency: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO payment_intents(id,order_id,idempotency_key,request_hash,amount_minor,currency,status) VALUES($1,$2,$3,$4,$5,$6,'pending')")
        .bind(id).bind(order_id).bind(key).bind(hash).bind(amount_minor).bind(currency).execute(pool).await?;
    Ok(())
}

pub async fn lock_payment(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<(String, Uuid)>, sqlx::Error> {
    sqlx::query_as("SELECT status,order_id FROM payment_intents WHERE id=$1 FOR UPDATE")
        .bind(id)
        .fetch_optional(&mut **tx)
        .await
}

pub async fn finish(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    status: &str,
    provider_ref: Option<&str>,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "UPDATE payment_intents SET status=$2,provider_ref=$3,updated_at=now() WHERE id=$1",
    )
    .bind(id)
    .bind(status)
    .bind(provider_ref)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

pub async fn provider_ref(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
) -> Result<Option<String>, sqlx::Error> {
    let row: Option<(Option<String>,)> =
        sqlx::query_as("SELECT provider_ref FROM payment_intents WHERE id=$1 FOR UPDATE")
            .bind(id)
            .fetch_optional(&mut **tx)
            .await?;
    Ok(row.and_then(|(value,)| value))
}

pub async fn existing_refund(
    tx: &mut Transaction<'_, Postgres>,
    payment_id: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    let row: Option<(Uuid,)> = sqlx::query_as("SELECT id FROM refunds WHERE payment_id=$1")
        .bind(payment_id)
        .fetch_optional(&mut **tx)
        .await?;
    Ok(row.map(|(id,)| id))
}

pub async fn insert_refund(
    tx: &mut Transaction<'_, Postgres>,
    id: Uuid,
    payment_id: Uuid,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO refunds(id,payment_id,status) VALUES($1,$2,'succeeded')")
        .bind(id)
        .bind(payment_id)
        .execute(&mut **tx)
        .await?;
    Ok(())
}

pub async fn audit(
    tx: &mut Transaction<'_, Postgres>,
    payment_id: Uuid,
    action: &str,
) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO audit_log(id,payment_id,action) VALUES($1,$2,$3)")
        .bind(Uuid::now_v7())
        .bind(payment_id)
        .bind(action)
        .execute(&mut **tx)
        .await?;
    Ok(())
}
