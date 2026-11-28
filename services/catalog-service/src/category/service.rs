use super::{
    model::{Category, WriteCategory},
    repository,
};
use crate::http::error::ApiError;
use axum::http::{HeaderMap, StatusCode};
use sqlx::PgPool;
use uuid::Uuid;
pub async fn list(pool: &PgPool, headers: &HeaderMap) -> Result<Vec<Category>, ApiError> {
    repository::list(pool).await.map_err(|error| {
        tracing::error!(%error,"category list failed");
        ApiError::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "INTERNAL",
            "database error",
            headers,
        )
    })
}
pub async fn create(
    pool: &PgPool,
    request: WriteCategory,
    headers: &HeaderMap,
) -> Result<Category, ApiError> {
    let category = request.normalize(Uuid::now_v7()).ok_or_else(|| {
        ApiError::new(
            StatusCode::BAD_REQUEST,
            "INVALID_REQUEST",
            "name is required",
            headers,
        )
    })?;
    repository::insert(pool, &category).await.map_err(|error| {
        if error
            .as_database_error()
            .and_then(|db| db.code())
            .as_deref()
            == Some("23505")
        {
            ApiError::new(
                StatusCode::CONFLICT,
                "CONFLICT",
                "category already exists",
                headers,
            )
        } else {
            tracing::error!(%error,"category create failed");
            ApiError::new(
                StatusCode::INTERNAL_SERVER_ERROR,
                "INTERNAL",
                "database error",
                headers,
            )
        }
    })?;
    Ok(category)
}
