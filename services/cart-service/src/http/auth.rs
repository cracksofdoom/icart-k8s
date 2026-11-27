use axum::http::HeaderMap;
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use rust_common::error::AppError;
use serde::Deserialize;
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

#[derive(Deserialize)]
struct Claims {
    sub: Uuid,
    exp: usize,
}

pub fn user_key(headers: &HeaderMap, secret: &str) -> Result<String, AppError> {
    let token = headers
        .get("authorization")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .ok_or(AppError::Unauthorized)?;
    let claims = jsonwebtoken::decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &Validation::new(Algorithm::HS256),
    )
    .map_err(|_| AppError::Unauthorized)?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| AppError::Internal)?
        .as_secs();
    if claims.claims.exp <= usize::try_from(now).map_err(|_| AppError::Internal)? {
        return Err(AppError::Unauthorized);
    }
    Ok(format!("cart:user:{}", claims.claims.sub))
}

pub fn cart_key(headers: &HeaderMap, secret: &str) -> Result<String, AppError> {
    if headers.contains_key("authorization") {
        return user_key(headers, secret);
    }
    let id = headers
        .get("x-guest-id")
        .and_then(|value| value.to_str().ok())
        .and_then(|value| Uuid::parse_str(value).ok())
        .filter(|id| id.get_version_num() == 4)
        .ok_or(AppError::Unauthorized)?;
    Ok(format!("cart:guest:{id}"))
}
