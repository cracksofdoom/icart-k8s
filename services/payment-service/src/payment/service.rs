use super::{
    provider::{MockProvider, PaymentProvider},
    repository,
};
use crate::{bootstrap::AppState, outbox};
use payment_service_domain::{ChargeRequest, PaymentView, RefundView};
use rust_common::error::AppError;
use serde_json::json;
use sha2::{Digest, Sha256};
use uuid::Uuid;

fn internal(error: impl std::fmt::Display) -> AppError {
    tracing::error!(error = %error, "payment operation failed");
    AppError::Internal
}

pub async fn charge(
    state: &AppState,
    request: ChargeRequest,
    key: &str,
) -> Result<PaymentView, AppError> {
    let currency = request.currency.to_ascii_uppercase();
    if request.order_id.is_nil()
        || request.amount_minor <= 0
        || !currency.bytes().all(|byte| byte.is_ascii_uppercase())
        || !(8..=128).contains(&key.len())
    {
        return Err(AppError::InvalidRequest);
    }
    let fingerprint: [u8; 32] = Sha256::digest(
        format!("{}:{}:{}", request.order_id, request.amount_minor, currency).as_bytes(),
    )
    .into();
    let existing = repository::by_key(&state.pool, key)
        .await
        .map_err(internal)?;
    let row = if let Some(row) = existing {
        row
    } else {
        let id = Uuid::now_v7();
        match repository::create_pending(
            &state.pool,
            id,
            request.order_id,
            key,
            &fingerprint,
            request.amount_minor,
            &currency,
        )
        .await
        {
            Ok(()) => repository::by_id(&state.pool, id)
                .await
                .map_err(internal)?
                .ok_or(AppError::Internal)?,
            Err(error)
                if error
                    .as_database_error()
                    .and_then(|db| db.code())
                    .as_deref()
                    == Some("23505") =>
            {
                repository::by_key(&state.pool, key)
                    .await
                    .map_err(internal)?
                    .ok_or(AppError::Conflict)?
            }
            Err(error) => return Err(internal(error)),
        }
    };
    if row.idempotency_key != key
        || row.request_hash.as_slice() != fingerprint
        || row.order_id != request.order_id
    {
        return Err(AppError::Conflict);
    }
    if row.status != "pending" {
        return Ok(row.into());
    }
    let provider = MockProvider;
    let provider_ref = provider
        .charge(row.order_id, row.amount_minor, &row.currency, key)
        .await
        .map_err(internal)?;
    let status = if provider_ref.is_some() {
        "succeeded"
    } else {
        "failed"
    };
    let mut tx = state.pool.begin().await.map_err(internal)?;
    let locked = repository::lock_payment(&mut tx, row.id)
        .await
        .map_err(internal)?
        .ok_or(AppError::Internal)?;
    if locked.0 == "pending" {
        repository::finish(&mut tx, row.id, status, provider_ref.as_deref())
            .await
            .map_err(internal)?;
        repository::audit(&mut tx, row.id, "payment.attempt")
            .await
            .map_err(internal)?;
        let event_type = if status == "succeeded" {
            "payment.payment.succeeded.v1"
        } else {
            "payment.payment.failed.v1"
        };
        outbox::repository::insert(&mut tx,row.id,row.order_id,event_type,json!({"payment_id":row.id,"order_id":row.order_id,"amount_minor":row.amount_minor,"currency":row.currency})).await.map_err(internal)?;
    }
    tx.commit().await.map_err(internal)?;
    repository::by_id(&state.pool, row.id)
        .await
        .map_err(internal)?
        .map(Into::into)
        .ok_or(AppError::Internal)
}

pub async fn refund(state: &AppState, payment_id: Uuid) -> Result<RefundView, AppError> {
    let mut tx = state.pool.begin().await.map_err(internal)?;
    let (status, order_id) = repository::lock_payment(&mut tx, payment_id)
        .await
        .map_err(internal)?
        .ok_or(AppError::NotFound)?;
    if let Some(id) = repository::existing_refund(&mut tx, payment_id)
        .await
        .map_err(internal)?
    {
        return Ok(RefundView {
            id,
            payment_id,
            status: "succeeded".to_owned(),
        });
    }
    if status != "succeeded" {
        return Err(AppError::Conflict);
    }
    let provider_ref = repository::provider_ref(&mut tx, payment_id)
        .await
        .map_err(internal)?
        .ok_or(AppError::Internal)?;
    MockProvider
        .refund(payment_id, &provider_ref)
        .await
        .map_err(internal)?;
    let id = Uuid::now_v7();
    repository::insert_refund(&mut tx, id, payment_id)
        .await
        .map_err(internal)?;
    repository::audit(&mut tx, payment_id, "payment.refund")
        .await
        .map_err(internal)?;
    outbox::repository::insert(
        &mut tx,
        payment_id,
        order_id,
        "payment.refund.succeeded.v1",
        json!({"payment_id":payment_id,"order_id":order_id,"refund_id":id}),
    )
    .await
    .map_err(internal)?;
    tx.commit().await.map_err(internal)?;
    Ok(RefundView {
        id,
        payment_id,
        status: "succeeded".to_owned(),
    })
}

pub async fn get(state: &AppState, id: Uuid) -> Result<PaymentView, AppError> {
    repository::by_id(&state.pool, id)
        .await
        .map_err(internal)?
        .map(Into::into)
        .ok_or(AppError::NotFound)
}
