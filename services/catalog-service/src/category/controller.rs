use super::{
    model::{Category, WriteCategory},
    service,
};
use crate::{
    bootstrap::AppState,
    http::{auth, error::ApiError, validated_json::ValidatedJson},
};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use rust_common::response::Success;
pub async fn list(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Success<Vec<Category>>>, ApiError> {
    Ok(Json(Success {
        data: service::list(&state.pool, &headers).await?,
    }))
}
pub async fn create(
    State(state): State<AppState>,
    headers: HeaderMap,
    ValidatedJson(input): ValidatedJson<WriteCategory>,
) -> Result<(StatusCode, Json<Success<Category>>), ApiError> {
    auth::admin(&headers, &state.jwt_secret)?;
    let category = service::create(&state.pool, input, &headers).await?;
    Ok((StatusCode::CREATED, Json(Success { data: category })))
}
