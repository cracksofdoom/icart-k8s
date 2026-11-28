use super::{
    model::{CreateRequest, ReplicaProduct},
    service::{self, ServiceError},
};
use crate::{
    bootstrap::App,
    http::{
        HttpError,
        auth::{AuthUser, InternalCaller},
        fail,
        validated_json::ValidatedJson,
    },
};
use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
};
use std::sync::Arc;
use uuid::Uuid;

fn http(error: ServiceError, headers: &HeaderMap) -> HttpError {
    match error {
        ServiceError::Invalid(m) => fail(StatusCode::BAD_REQUEST, "INVALID_REQUEST", m, headers),
        ServiceError::Conflict(m) => fail(StatusCode::CONFLICT, "CONFLICT", m, headers),
        ServiceError::NotFound(m) => fail(StatusCode::NOT_FOUND, "NOT_FOUND", m, headers),
        ServiceError::Forbidden(m) => fail(StatusCode::FORBIDDEN, "FORBIDDEN", m, headers),
        ServiceError::Internal(m) => {
            fail(StatusCode::INTERNAL_SERVER_ERROR, "INTERNAL", m, headers)
        }
    }
}

pub async fn create(
    State(app): State<Arc<App>>,
    user: AuthUser,
    headers: HeaderMap,
    ValidatedJson(req): ValidatedJson<CreateRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), HttpError> {
    let key = headers
        .get("idempotency-key")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    let view = service::create(&app.db, user.id, key, req)
        .await
        .map_err(|e| http(e, &headers))?;
    Ok((StatusCode::ACCEPTED, Json(serde_json::json!({"data":view}))))
}

pub async fn get(
    State(app): State<Arc<App>>,
    user: AuthUser,
    Path(raw): Path<String>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, HttpError> {
    let id = Uuid::parse_str(&raw).map_err(|_| {
        fail(
            StatusCode::BAD_REQUEST,
            "INVALID_REQUEST",
            "invalid order id",
            &headers,
        )
    })?;
    let view = service::get(&app.db, user.id, user.is_admin(), id)
        .await
        .map_err(|e| http(e, &headers))?;
    Ok(Json(serde_json::json!({"data":view})))
}

pub async fn replica(
    State(app): State<Arc<App>>,
    _caller: InternalCaller,
    headers: HeaderMap,
    ValidatedJson(product): ValidatedJson<ReplicaProduct>,
) -> Result<Json<serde_json::Value>, HttpError> {
    let product = service::upsert_replica(&app.db, product)
        .await
        .map_err(|e| http(e, &headers))?;
    Ok(Json(serde_json::json!({"data":product})))
}
