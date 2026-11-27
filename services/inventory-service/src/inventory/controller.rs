use super::{model::ReservationView, service};
use crate::{
    bootstrap::AppState,
    http::{auth, validated_json::ValidatedJson},
};
use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};
use inventory_service_domain::{ReserveRequest, StockRequest, StockView};
use rust_common::{error::AppError, response::Success};
use uuid::Uuid;

pub async fn stock(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Success<StockView>>, AppError> {
    auth::admin(&headers, &state.jwt_secret)?;
    Ok(Json(Success {
        data: service::stock(&state, id).await?,
    }))
}

pub async fn set_stock(
    State(state): State<AppState>,
    headers: HeaderMap,
    ValidatedJson(body): ValidatedJson<StockRequest>,
) -> Result<Json<Success<StockView>>, AppError> {
    auth::admin(&headers, &state.jwt_secret)?;
    Ok(Json(Success {
        data: service::set_stock(&state, body).await?,
    }))
}

pub async fn reserve(
    State(state): State<AppState>,
    headers: HeaderMap,
    ValidatedJson(body): ValidatedJson<ReserveRequest>,
) -> Result<(StatusCode, Json<Success<ReservationView>>), AppError> {
    auth::internal(&headers, &state.internal_token)?;
    Ok((
        StatusCode::CREATED,
        Json(Success {
            data: service::reserve(&state, body).await?,
        }),
    ))
}

pub async fn release(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Success<ReservationView>>, AppError> {
    auth::internal(&headers, &state.internal_token)?;
    Ok(Json(Success {
        data: service::transition(&state, id, false).await?,
    }))
}

pub async fn commit(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<Success<ReservationView>>, AppError> {
    auth::internal(&headers, &state.internal_token)?;
    Ok(Json(Success {
        data: service::transition(&state, id, true).await?,
    }))
}
