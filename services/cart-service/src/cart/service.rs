use super::{model::CartView, repository};
use cart_service_domain::Item;
use deadpool_redis::Pool;
use rust_common::error::AppError;
use uuid::Uuid;

fn unavailable(error: impl std::fmt::Display) -> AppError {
    tracing::error!(error = %error, "cart Redis operation failed");
    AppError::Unavailable
}

pub async fn get(pool: &Pool, key: &str) -> Result<CartView, AppError> {
    let data = repository::get(pool, key).await.map_err(unavailable)?;
    let mut items = Vec::with_capacity(data.len());
    for (id, quantity) in data {
        let product_id = Uuid::parse_str(&id).map_err(|_| AppError::Internal)?;
        items.push(Item {
            product_id,
            quantity,
        });
    }
    items.sort_by_key(|item| item.product_id);
    Ok(CartView { items })
}

pub async fn add(
    pool: &Pool,
    key: &str,
    product_id: Uuid,
    quantity: u32,
) -> Result<CartView, AppError> {
    if repository::add(pool, key, &product_id.to_string(), quantity)
        .await
        .map_err(unavailable)?
        < 0
    {
        return Err(AppError::InvalidRequest);
    }
    get(pool, key).await
}

pub async fn set(
    pool: &Pool,
    key: &str,
    product_id: Uuid,
    quantity: u32,
) -> Result<CartView, AppError> {
    repository::set(pool, key, &product_id.to_string(), quantity)
        .await
        .map_err(unavailable)?;
    get(pool, key).await
}

pub async fn remove(pool: &Pool, key: &str, product_id: Uuid) -> Result<(), AppError> {
    repository::remove(pool, key, &product_id.to_string())
        .await
        .map_err(unavailable)
}

pub async fn clear(pool: &Pool, key: &str) -> Result<(), AppError> {
    repository::clear(pool, key).await.map_err(unavailable)
}

pub async fn merge(pool: &Pool, guest_id: Uuid, user_key: &str) -> Result<CartView, AppError> {
    if guest_id.get_version_num() != 4 {
        return Err(AppError::InvalidRequest);
    }
    let guest_key = format!("cart:guest:{guest_id}");
    if repository::merge(pool, &guest_key, user_key)
        .await
        .map_err(unavailable)?
        < 0
    {
        return Err(AppError::InvalidRequest);
    }
    get(pool, user_key).await
}
