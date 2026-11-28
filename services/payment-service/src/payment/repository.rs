use super::model::PaymentRow;
use sqlx::{PgPool, Postgres, Transaction};
use uuid::Uuid;

pub async fn by_key(pool: &PgPool, key: &str) -> Result<Option<PaymentRow>, sqlx::Error> {
    sqlx::query_as::<_, PaymentRow>("SELECT id,order_id,idempotency_key,request_hash,amount_minor,currency,status,request_ref,provider_ref,phone FROM payment_intents WHERE idempotency_key=$1")
        .bind(key).fetch_optional(pool).await
}

pub async fn by_id(pool: &PgPool, id: Uuid) -> Result<Option<PaymentRow>, sqlx::Error> {
    sqlx::query_as::<_, PaymentRow>("SELECT id,order_id,idempotency_key,request_hash,amount_minor,currency,status,request_ref,provider_ref,phone FROM payment_intents WHERE id=$1")
        .bind(id).fetch_optional(pool).await
}

pub struct NewPayment<'a> {
    pub id: Uuid,
    pub order_id: Uuid,
    pub key: &'a str,
    pub hash: &'a [u8],
    pub amount_minor: i64,
    pub currency: &'a str,
    pub request_ref: Uuid,
    pub phone: &'a str,
}

pub async fn create_pending(pool: &PgPool, payment: NewPayment<'_>) -> Result<(), sqlx::Error> {
    sqlx::query("INSERT INTO payment_intents(id,order_id,idempotency_key,request_hash,amount_minor,currency,status,request_ref,phone) VALUES($1,$2,$3,$4,$5,$6,'pending',$7,$8)")
        .bind(payment.id).bind(payment.order_id).bind(payment.key).bind(payment.hash).bind(payment.amount_minor).bind(payment.currency).bind(payment.request_ref).bind(payment.phone).execute(pool).await?;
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
