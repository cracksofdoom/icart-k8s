use super::{model::Tokens, service};
use crate::{bootstrap::AppState, http::validated_json::ValidatedJson};
use axum::{Json, extract::State, http::StatusCode};
use identity_service_domain::{Credentials, RefreshRequest, UserView};
use rust_common::{error::AppError, response::Success};

pub async fn signup(
    State(state): State<AppState>,
    ValidatedJson(body): ValidatedJson<Credentials>,
) -> Result<(StatusCode, Json<Success<UserView>>), AppError> {
    let data = service::signup(&state, body).await?;
    Ok((StatusCode::CREATED, Json(Success { data })))
}

pub async fn signin(
    State(state): State<AppState>,
    ValidatedJson(body): ValidatedJson<Credentials>,
) -> Result<Json<Success<Tokens>>, AppError> {
    let data = service::signin(&state, body).await?;
    Ok(Json(Success { data }))
}

pub async fn refresh(
    State(state): State<AppState>,
    ValidatedJson(body): ValidatedJson<RefreshRequest>,
) -> Result<Json<Success<Tokens>>, AppError> {
    let data = service::refresh(&state, body).await?;
    Ok(Json(Success { data }))
}

pub async fn logout(
    State(state): State<AppState>,
    ValidatedJson(body): ValidatedJson<RefreshRequest>,
) -> Result<StatusCode, AppError> {
    service::logout(&state, body).await?;
    Ok(StatusCode::NO_CONTENT)
}
