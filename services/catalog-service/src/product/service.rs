use super::{
    model::{Page, Product, WriteProduct},
    repository,
};
use crate::{bootstrap::AppState, http::error::ApiError, outbox};
use axum::http::{HeaderMap, StatusCode};
use redis::AsyncCommands;
use serde_json::json;
use uuid::Uuid;
fn internal(error: impl std::fmt::Display, message: &'static str, headers: &HeaderMap) -> ApiError {
    tracing::error!(%error,"catalog product operation failed");
    ApiError::new(
        StatusCode::INTERNAL_SERVER_ERROR,
        "INTERNAL",
        message,
        headers,
    )
}
pub async fn by_id(state: &AppState, id: Uuid, headers: &HeaderMap) -> Result<Product, ApiError> {
    let key = format!("catalog:product:{id}");
    match state.redis.get_multiplexed_async_connection().await {
        Ok(mut conn) => match conn.get::<_, Option<String>>(&key).await {
            Ok(Some(value)) => {
                if let Ok(product) = serde_json::from_str::<Product>(&value) {
                    return Ok(product);
                }
            }
            Ok(None) => {}
            Err(error) => tracing::warn!(%error,"catalog cache read failed"),
        },
        Err(error) => tracing::warn!(%error,"catalog cache connect failed"),
    }
    let product = repository::by_id(&state.pool, id)
        .await
        .map_err(|e| internal(e, "product read failed", headers))?
        .ok_or_else(|| {
            ApiError::new(
                StatusCode::NOT_FOUND,
                "NOT_FOUND",
                "product not found",
                headers,
            )
        })?;
    if let Ok(mut conn) = state.redis.get_multiplexed_async_connection().await
        && let Ok(encoded) = serde_json::to_string(&product)
    {
        let jitter = (time::OffsetDateTime::now_utc()
            .unix_timestamp_nanos()
            .unsigned_abs()
            % 30) as u64;
        if let Err(error) = conn.set_ex::<_, _, ()>(key, encoded, 60 + jitter).await {
            tracing::warn!(%error,"catalog cache write failed")
        }
    }
    Ok(product)
}
pub async fn list(
    state: &AppState,
    cursor: Uuid,
    category: Uuid,
    name: &str,
    limit: usize,
    headers: &HeaderMap,
) -> Result<Page, ApiError> {
    let mut items = repository::list(&state.pool, cursor, category, name, (limit + 1) as i64)
        .await
        .map_err(|e| internal(e, "product list failed", headers))?;
    let next_cursor = if items.len() > limit {
        items.truncate(limit);
        items.last().map(|p| p.id.to_string()).unwrap_or_default()
    } else {
        String::new()
    };
    Ok(Page { items, next_cursor })
}
pub async fn create(
    state: &AppState,
    input: WriteProduct,
    headers: &HeaderMap,
) -> Result<Product, ApiError> {
    let product = input.normalize(Uuid::now_v7()).ok_or_else(|| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "INVALID_REQUEST",
            "invalid product",
            headers,
        )
    })?;
    let mut tx = state
        .pool
        .begin()
        .await
        .map_err(|e| internal(e, "product create failed", headers))?;
    repository::insert(&mut tx, &product)
        .await
        .map_err(|e| internal(e, "product create failed", headers))?;
    outbox::repository::insert(&mut tx,product.id,"catalog.product.created.v1",json!({"product_id":product.id,"name":product.name,"price_minor":product.price_minor,"currency":product.currency})).await.map_err(|e|internal(e,"product create failed",headers))?;
    tx.commit()
        .await
        .map_err(|e| internal(e, "product create failed", headers))?;
    Ok(product)
}
pub async fn update(
    state: &AppState,
    id: Uuid,
    input: WriteProduct,
    headers: &HeaderMap,
) -> Result<Product, ApiError> {
    let product = input.normalize(id).ok_or_else(|| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "INVALID_REQUEST",
            "invalid product",
            headers,
        )
    })?;
    let mut tx = state
        .pool
        .begin()
        .await
        .map_err(|e| internal(e, "product update failed", headers))?;
    if !repository::update(&mut tx, &product)
        .await
        .map_err(|e| internal(e, "product update failed", headers))?
    {
        return Err(ApiError::new(
            StatusCode::NOT_FOUND,
            "NOT_FOUND",
            "product not found",
            headers,
        ));
    }
    outbox::repository::insert(&mut tx,id,"catalog.product.updated.v1",json!({"product_id":id,"name":product.name,"price_minor":product.price_minor,"currency":product.currency})).await.map_err(|e|internal(e,"product update failed",headers))?;
    tx.commit()
        .await
        .map_err(|e| internal(e, "product update failed", headers))?;
    if let Ok(mut conn) = state.redis.get_multiplexed_async_connection().await
        && let Err(error) = conn.del::<_, ()>(format!("catalog:product:{id}")).await
    {
        tracing::warn!(%error,"catalog cache invalidation failed")
    }
    Ok(product)
}
