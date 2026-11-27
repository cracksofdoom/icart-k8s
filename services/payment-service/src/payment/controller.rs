use super::service;
use crate::{
    bootstrap::AppState,
    http::{auth, validated_json::ValidatedJson},
};
use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};
use payment_service_domain::{ChargeRequest, PaymentView, RefundView};
use rust_common::{error::AppError, response::Success};
use uuid::Uuid;

pub async fn charge(
    State(state): State<AppState>,
    headers: HeaderMap,
    ValidatedJson(body): ValidatedJson<ChargeRequest>,
) -> Result<(StatusCode, Json<Success<PaymentView>>), AppError> {
    auth::internal(&headers, &state.internal_token)?;
    let key = headers
        .get("idempotency-key")
        .and_then(|value| value.to_str().ok())
        .ok_or(AppError::InvalidRequest)?;
    Ok((
        StatusCode::CREATED,
        Json(Success {
            data: service::charge(&state, body, key).await?,
        }),
    ))
}

pub async fn refund(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Success<RefundView>>, AppError> {
    auth::internal(&headers, &state.internal_token)?;
    Ok(Json(Success {
        data: service::refund(&state, id).await?,
    }))
}

pub async fn get(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Success<PaymentView>>, AppError> {
    auth::internal(&headers, &state.internal_token)?;
    Ok(Json(Success {
        data: service::get(&state, id).await?,
    }))
}
