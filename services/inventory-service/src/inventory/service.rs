use super::{model::ReservationView, repository};
use crate::{bootstrap::AppState, outbox};
use inventory_service_domain::{ReserveRequest, StockRequest, StockView, available};
use rust_common::error::AppError;
use serde_json::json;
use uuid::Uuid;

fn internal(error: impl std::fmt::Display) -> AppError {
    tracing::error!(error = %error, "inventory operation failed");
    AppError::Internal
}

pub async fn stock(state: &AppState, product_id: Uuid) -> Result<StockView, AppError> {
    repository::stock(&state.pool, product_id)
        .await
        .map_err(internal)?
        .ok_or(AppError::NotFound)
}

pub async fn set_stock(state: &AppState, request: StockRequest) -> Result<StockView, AppError> {
    if request.product_id.is_nil() {
        return Err(AppError::InvalidRequest);
    }
    if !repository::set_stock(&state.pool, request.product_id, request.on_hand)
        .await
        .map_err(internal)?
    {
        return Err(AppError::Conflict);
    }
    stock(state, request.product_id).await
}

pub async fn reserve(
    state: &AppState,
    mut request: ReserveRequest,
) -> Result<ReservationView, AppError> {
    if request.order_id.is_nil()
        || request
            .items
            .iter()
            .any(|item| item.product_id.is_nil() || item.quantity <= 0)
    {
        return Err(AppError::InvalidRequest);
    }
    request.items.sort_by_key(|item| item.product_id);
    if request
        .items
        .windows(2)
        .any(|pair| pair[0].product_id == pair[1].product_id)
    {
        return Err(AppError::InvalidRequest);
    }
    let mut tx = state.pool.begin().await.map_err(internal)?;
    if !repository::create_batch(&mut tx, request.order_id)
        .await
        .map_err(internal)?
    {
        let status = repository::batch_status(&mut tx, request.order_id)
            .await
            .map_err(internal)?;
        if status.as_deref() != Some("reserved") {
            return Err(AppError::Conflict);
        }
        let prior = repository::batch_items(&mut tx, request.order_id)
            .await
            .map_err(internal)?;
        let matches = prior.len() == request.items.len()
            && prior
                .iter()
                .zip(&request.items)
                .all(|((product_id, quantity), item)| {
                    *product_id == item.product_id && *quantity == item.quantity
                });
        return if matches {
            Ok(ReservationView {
                order_id: request.order_id,
                status: "reserved",
            })
        } else {
            Err(AppError::Conflict)
        };
    }
    for item in &request.items {
        let (on_hand, reserved) = repository::lock_stock(&mut tx, item.product_id)
            .await
            .map_err(internal)?
            .ok_or(AppError::NotFound)?;
        if available(on_hand, reserved).is_none_or(|count| count < item.quantity) {
            return Err(AppError::Conflict);
        }
        repository::reserve_item(&mut tx, request.order_id, item)
            .await
            .map_err(internal)?;
    }
    outbox::repository::insert(
        &mut tx,
        request.order_id,
        "inventory.stock.reserved.v1",
        json!({"order_id":request.order_id,"items":request.items}),
    )
    .await
    .map_err(internal)?;
    tx.commit().await.map_err(internal)?;
    Ok(ReservationView {
        order_id: request.order_id,
        status: "reserved",
    })
}

pub async fn transition(
    state: &AppState,
    order_id: Uuid,
    commit: bool,
) -> Result<ReservationView, AppError> {
    let target = if commit { "committed" } else { "released" };
    let mut tx = state.pool.begin().await.map_err(internal)?;
    let status = repository::batch_status(&mut tx, order_id)
        .await
        .map_err(internal)?
        .ok_or(AppError::NotFound)?;
    if status == target {
        return Ok(ReservationView {
            order_id,
            status: target,
        });
    }
    if status != "reserved" {
        return Err(AppError::Conflict);
    }
    let items = repository::batch_items(&mut tx, order_id)
        .await
        .map_err(internal)?;
    for (product_id, quantity) in items {
        repository::finish_item(&mut tx, product_id, quantity, commit)
            .await
            .map_err(internal)?;
    }
    repository::set_batch_status(&mut tx, order_id, target)
        .await
        .map_err(internal)?;
    let event_type = if commit {
        "inventory.stock.committed.v1"
    } else {
        "inventory.stock.released.v1"
    };
    outbox::repository::insert(&mut tx, order_id, event_type, json!({"order_id":order_id}))
        .await
        .map_err(internal)?;
    tx.commit().await.map_err(internal)?;
    Ok(ReservationView {
        order_id,
        status: target,
    })
}
