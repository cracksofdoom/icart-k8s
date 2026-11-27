use super::{model::CartView, service};
use crate::{
    bootstrap::AppState,
    http::{auth, validated_json::ValidatedJson},
};
use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};
use cart_service_domain::{ItemRequest, MergeRequest, QuantityRequest};
use rust_common::{error::AppError, response::Success};
use uuid::Uuid;

pub async fn get(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Success<CartView>>, AppError> {
    let key = auth::cart_key(&headers, &state.jwt_secret)?;
    Ok(Json(Success {
        data: service::get(&state.redis, &key).await?,
    }))
}

pub async fn add(
    State(state): State<AppState>,
    headers: HeaderMap,
    ValidatedJson(body): ValidatedJson<ItemRequest>,
) -> Result<Json<Success<CartView>>, AppError> {
    let key = auth::cart_key(&headers, &state.jwt_secret)?;
    Ok(Json(Success {
        data: service::add(&state.redis, &key, body.product_id, body.quantity).await?,
    }))
}

pub async fn set(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    ValidatedJson(body): ValidatedJson<QuantityRequest>,
) -> Result<Json<Success<CartView>>, AppError> {
    let key = auth::cart_key(&headers, &state.jwt_secret)?;
    Ok(Json(Success {
        data: service::set(&state.redis, &key, id, body.quantity).await?,
    }))
}

pub async fn remove(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, AppError> {
    let key = auth::cart_key(&headers, &state.jwt_secret)?;
    service::remove(&state.redis, &key, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn clear(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<StatusCode, AppError> {
    let key = auth::cart_key(&headers, &state.jwt_secret)?;
    service::clear(&state.redis, &key).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn merge(
    State(state): State<AppState>,
    headers: HeaderMap,
    ValidatedJson(body): ValidatedJson<MergeRequest>,
) -> Result<Json<Success<CartView>>, AppError> {
    let key = auth::user_key(&headers, &state.jwt_secret)?;
    Ok(Json(Success {
        data: service::merge(&state.redis, body.guest_id, &key).await?,
    }))
}
