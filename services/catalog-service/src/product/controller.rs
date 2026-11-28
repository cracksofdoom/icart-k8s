use super::{
    model::{Page, Product, WriteProduct},
    service,
};
use crate::{
    bootstrap::AppState,
    http::{auth, error::ApiError, validated_json::ValidatedJson},
};
use axum::{
    Json,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
};
use rust_common::response::Success;
use serde::Deserialize;
use uuid::Uuid;
#[derive(Default, Deserialize)]
pub struct ListQuery {
    limit: Option<String>,
    cursor: Option<String>,
    category_id: Option<String>,
    name: Option<String>,
}
fn parse_id(raw: &str, message: &'static str, headers: &HeaderMap) -> Result<Uuid, ApiError> {
    Uuid::parse_str(raw)
        .map_err(|_| ApiError::new(StatusCode::BAD_REQUEST, "INVALID_REQUEST", message, headers))
}
pub async fn get(
    State(state): State<AppState>,
    Path(raw): Path<String>,
    headers: HeaderMap,
) -> Result<Json<Success<Product>>, ApiError> {
    let id = parse_id(&raw, "invalid product id", &headers)?;
    Ok(Json(Success {
        data: service::by_id(&state, id, &headers).await?,
    }))
}
pub async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<ListQuery>,
) -> Result<Json<Success<Page>>, ApiError> {
    let limit = match query.limit.as_deref().filter(|s| !s.is_empty()) {
        Some(raw) => raw
            .parse::<usize>()
            .ok()
            .filter(|n| (1..=100).contains(n))
            .ok_or_else(|| {
                ApiError::new(
                    StatusCode::BAD_REQUEST,
                    "INVALID_REQUEST",
                    "limit must be 1 to 100",
                    &headers,
                )
            })?,
        None => 20,
    };
    let cursor = match query.cursor.as_deref().filter(|s| !s.is_empty()) {
        Some(raw) => parse_id(raw, "invalid cursor", &headers)?,
        None => Uuid::nil(),
    };
    let category = match query.category_id.as_deref().filter(|s| !s.is_empty()) {
        Some(raw) => parse_id(raw, "invalid category id", &headers)?,
        None => Uuid::nil(),
    };
    Ok(Json(Success {
        data: service::list(
            &state,
            cursor,
            category,
            query.name.as_deref().unwrap_or(""),
            limit,
            &headers,
        )
        .await?,
    }))
}
pub async fn create(
    State(state): State<AppState>,
    headers: HeaderMap,
    ValidatedJson(input): ValidatedJson<WriteProduct>,
) -> Result<(StatusCode, Json<Success<Product>>), ApiError> {
    auth::admin(&headers, &state.jwt_secret)?;
    Ok((
        StatusCode::CREATED,
        Json(Success {
            data: service::create(&state, input, &headers).await?,
        }),
    ))
}
pub async fn update(
    State(state): State<AppState>,
    Path(raw): Path<String>,
    headers: HeaderMap,
    ValidatedJson(input): ValidatedJson<WriteProduct>,
) -> Result<Json<Success<Product>>, ApiError> {
    auth::admin(&headers, &state.jwt_secret)?;
    let id = parse_id(&raw, "invalid product id", &headers)?;
    Ok(Json(Success {
        data: service::update(&state, id, input, &headers).await?,
    }))
}
