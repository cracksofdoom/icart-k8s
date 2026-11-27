use axum::http::HeaderMap;
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use rust_common::error::AppError;
use serde::Deserialize;
use subtle::ConstantTimeEq;

#[derive(Deserialize)]
struct Claims {
    role: String,
}

pub fn admin(headers: &HeaderMap, secret: &str) -> Result<(), AppError> {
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
    if claims.claims.role != "admin" {
        return Err(AppError::Unauthorized);
    }
    Ok(())
}

pub fn internal(headers: &HeaderMap, token: &str) -> Result<(), AppError> {
    let supplied = headers
        .get("x-internal-token")
        .and_then(|value| value.to_str().ok())
        .ok_or(AppError::Unauthorized)?;
    if supplied.as_bytes().ct_eq(token.as_bytes()).unwrap_u8() != 1 {
        return Err(AppError::Unauthorized);
    }
    Ok(())
}
