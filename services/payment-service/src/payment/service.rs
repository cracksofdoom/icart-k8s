use super::{provider::Collection, repository};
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

fn provider_error(error: impl std::fmt::Display) -> AppError {
    tracing::warn!(error = %error, "MarzPay request failed; payment remains pending");
    AppError::Unavailable
}

fn normalized_phone(raw: &str) -> Option<String> {
    let mut digits = raw
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect::<String>();
    if digits.starts_with("00") {
        digits.drain(..2);
    }
    if digits.starts_with("2560") {
        digits.replace_range(3..4, "");
    } else if let Some(local) = digits.strip_prefix('0') {
        digits = format!("256{local}");
    } else if !digits.starts_with("256") {
        digits.insert_str(0, "256");
    }
    if digits.len() != 12 || !digits.starts_with("256") {
        return None;
    }
    let prefix = digits[3..6].parse::<u16>().ok()?;
    if !(760..=789).contains(&prefix)
        && !(310..=319).contains(&prefix)
        && !(390..=399).contains(&prefix)
        && !(700..=705).contains(&prefix)
        && !(750..=759).contains(&prefix)
    {
        return None;
    }
    Some(format!("+{digits}"))
}

pub async fn charge(
    state: &AppState,
    request: ChargeRequest,
    key: &str,
) -> Result<PaymentView, AppError> {
    let currency = request.currency.to_ascii_uppercase();
    let phone = normalized_phone(&request.phone).ok_or(AppError::InvalidRequest)?;
    if request.order_id.is_nil()
        || currency != "UGX"
        || !(500..=10_000_000).contains(&request.amount_minor)
        || !(8..=128).contains(&key.len())
    {
        return Err(AppError::InvalidRequest);
    }
    if !state.provider.configured() {
        return Err(AppError::Unavailable);
    }
    let fingerprint: [u8; 32] = Sha256::digest(
        format!(
            "{}:{}:{}:{}",
            request.order_id, request.amount_minor, currency, phone
        )
        .as_bytes(),
    )
    .into();
    let row = if let Some(row) = repository::by_key(&state.pool, key)
        .await
        .map_err(internal)?
    {
        row
    } else {
        let id = Uuid::now_v7();
        match repository::create_pending(
            &state.pool,
            repository::NewPayment {
                id,
                order_id: request.order_id,
                key,
                hash: &fingerprint,
                amount_minor: request.amount_minor,
                currency: &currency,
                request_ref: Uuid::new_v4(),
                phone: &phone,
            },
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
    let reference = row.request_ref.ok_or(AppError::Unavailable)?;
    let mut tx = state.pool.begin().await.map_err(internal)?;
    let locked = repository::lock_payment(&mut tx, row.id)
        .await
        .map_err(internal)?
        .ok_or(AppError::Internal)?;
    if locked.0 != "pending" {
        tx.commit().await.map_err(internal)?;
        return repository::by_id(&state.pool, row.id)
            .await
            .map_err(internal)?
            .map(Into::into)
            .ok_or(AppError::Internal);
    }
    // Look up the stable merchant reference before trying to create. A timed-out POST may
    // already have reached MarzPay; using this reference prevents a second collection.
    let collection = if let Some(uuid) = row.provider_ref.as_deref() {
        state
            .provider
            .details(uuid, reference, row.amount_minor)
            .await
            .map_err(provider_error)?
    } else if let Some(found) = state
        .provider
        .by_reference(reference)
        .await
        .map_err(provider_error)?
    {
        match found {
            Collection::Pending(Some(uuid))
            | Collection::Succeeded(uuid)
            | Collection::Failed(uuid) => state
                .provider
                .details(&uuid, reference, row.amount_minor)
                .await
                .map_err(provider_error)?,
            Collection::Pending(None) => return Err(AppError::Unavailable),
        }
    } else {
        state
            .provider
            .create(reference, &phone, row.amount_minor)
            .await
            .map_err(provider_error)?
    };
    let (status, uuid) = match collection {
        Collection::Pending(uuid) => ("pending", uuid),
        Collection::Succeeded(uuid) => ("succeeded", Some(uuid)),
        Collection::Failed(uuid) => ("failed", Some(uuid)),
    };
    // Terminal results from the create response are verified through the details API.
    let (status, uuid) = if status != "pending" {
        let verified = state
            .provider
            .details(
                uuid.as_deref().ok_or(AppError::Unavailable)?,
                reference,
                row.amount_minor,
            )
            .await
            .map_err(provider_error)?;
        match verified {
            Collection::Pending(uuid) => ("pending", uuid),
            Collection::Succeeded(uuid) => ("succeeded", Some(uuid)),
            Collection::Failed(uuid) => ("failed", Some(uuid)),
        }
    } else {
        (status, uuid)
    };
    repository::finish(&mut tx, row.id, status, uuid.as_deref())
        .await
        .map_err(internal)?;
    if status != "pending" {
        repository::audit(&mut tx, row.id, "payment.attempt")
            .await
            .map_err(internal)?;
        let event_type = if status == "succeeded" {
            "payment.payment.succeeded.v1"
        } else {
            "payment.payment.failed.v1"
        };
        outbox::repository::insert(&mut tx, row.id, row.order_id, event_type,
            json!({"payment_id":row.id,"order_id":row.order_id,"amount_minor":row.amount_minor,"currency":row.currency}))
            .await.map_err(internal)?;
    }
    tx.commit().await.map_err(internal)?;
    repository::by_id(&state.pool, row.id)
        .await
        .map_err(internal)?
        .map(Into::into)
        .ok_or(AppError::Internal)
}

pub async fn refund(_state: &AppState, _payment_id: Uuid) -> Result<RefundView, AppError> {
    // MarzPay exposes no merchant refund endpoint. Never emit a refund success event
    // until the provider supplies a verifiable refund operation.
    Err(AppError::Unavailable)
}

pub async fn get(state: &AppState, id: Uuid) -> Result<PaymentView, AppError> {
    repository::by_id(&state.pool, id)
        .await
        .map_err(internal)?
        .map(Into::into)
        .ok_or(AppError::NotFound)
}
