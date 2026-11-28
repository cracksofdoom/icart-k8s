use super::{
    model::{CreateRequest, Item, ReplicaProduct, View},
    repository,
};
use order_service_domain::{MAX_ITEMS, normalize_phone, valid_email, valid_quantity, valid_total};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

pub enum ServiceError {
    Invalid(&'static str),
    Conflict(&'static str),
    NotFound(&'static str),
    Forbidden(&'static str),
    Internal(&'static str),
}

const INVALID_ORDER: &str = "invalid order or missing product replica";

fn invalid() -> ServiceError {
    ServiceError::Invalid(INVALID_ORDER)
}
fn internal() -> ServiceError {
    ServiceError::Internal("order create failed")
}

pub async fn get(db: &PgPool, user: Uuid, is_admin: bool, id: Uuid) -> Result<View, ServiceError> {
    let view = repository::by_id(db, id)
        .await
        .map_err(|_| ServiceError::Internal("order read failed"))?
        .ok_or(ServiceError::NotFound("order not found"))?;
    if view.user_id != user && !is_admin {
        return Err(ServiceError::Forbidden("order belongs to another user"));
    }
    Ok(view)
}

pub async fn create(
    db: &PgPool,
    user: Uuid,
    key: &str,
    mut req: CreateRequest,
) -> Result<View, ServiceError> {
    if key.len() < 8 || key.len() > 128 {
        return Err(invalid());
    }
    if req.items.is_empty() || req.items.len() > MAX_ITEMS || !valid_email(&req.email) {
        return Err(invalid());
    }
    req.phone = normalize_phone(&req.phone).ok_or_else(invalid)?;
    req.items.sort_by_key(|item| item.product_id);
    if req.items.iter().enumerate().any(|(i, item)| {
        item.product_id.is_nil()
            || !valid_quantity(item.quantity)
            || (i > 0 && item.product_id == req.items[i - 1].product_id)
    }) {
        return Err(invalid());
    }
    // Match encoding/json field order used by the Go idempotency hash.
    let canonical = format!(
        "{{\"items\":{},\"phone\":{},\"email\":{}}}",
        serde_json::to_string(&req.items).map_err(|_| invalid())?,
        serde_json::to_string(&req.phone).map_err(|_| invalid())?,
        serde_json::to_string(&req.email).map_err(|_| invalid())?
    );
    let hash = Sha256::digest(canonical.as_bytes()).to_vec();

    let mut tx = db.begin().await.map_err(|_| internal())?;
    if let Some((id, prior)) = repository::find_by_idempotency(&mut tx, user, key)
        .await
        .map_err(|_| internal())?
    {
        if hash != prior {
            return Err(ServiceError::Conflict(
                "idempotency key reused with different request",
            ));
        }
        drop(tx);
        return repository::by_id(db, id)
            .await
            .map_err(|_| internal())?
            .ok_or_else(internal);
    }

    let id = Uuid::now_v7();
    let mut view = View {
        id,
        user_id: user,
        state: "PENDING".into(),
        total_minor: 0,
        currency: String::new(),
        items: Vec::new(),
        phone: req.phone,
        email: req.email,
    };
    for entry in req.items {
        let product = repository::product_snapshot(&mut tx, entry.product_id)
            .await
            .map_err(|_| internal())?
            .ok_or_else(invalid)?;
        if !view.currency.is_empty() && view.currency != product.currency {
            return Err(invalid());
        }
        view.currency = product.currency;
        let line = product
            .price_minor
            .checked_mul(entry.quantity)
            .ok_or_else(invalid)?;
        view.total_minor = view.total_minor.checked_add(line).ok_or_else(invalid)?;
        view.items.push(Item {
            product_id: entry.product_id,
            name: product.name,
            price_minor: product.price_minor,
            quantity: entry.quantity,
        });
    }
    if !valid_total(&view.currency, view.total_minor) {
        return Err(invalid());
    }
    repository::insert_order(&mut tx, &view, key, &hash)
        .await
        .map_err(|_| internal())?;
    for item in &view.items {
        repository::insert_item(&mut tx, id, item)
            .await
            .map_err(|_| internal())?;
    }
    repository::write_event(
        &mut tx,
        id,
        "order.order.created.v1",
        serde_json::json!({"order_id":id,"user_id":user,"total_minor":view.total_minor,"currency":view.currency}),
    )
    .await
    .map_err(|_| internal())?;
    repository::audit(&mut tx, id, "PENDING")
        .await
        .map_err(|_| internal())?;
    tx.commit().await.map_err(|_| internal())?;
    Ok(view)
}

pub async fn upsert_replica(
    db: &PgPool,
    product: ReplicaProduct,
) -> Result<ReplicaProduct, ServiceError> {
    if product.product_id.is_nil()
        || product.name.trim().is_empty()
        || product.price_minor < 0
        || product.currency.len() != 3
    {
        return Err(ServiceError::Invalid("invalid product snapshot"));
    }
    repository::upsert_replica(db, &product)
        .await
        .map_err(|_| ServiceError::Internal("replica update failed"))?;
    Ok(product)
}
