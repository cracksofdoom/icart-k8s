use axum::http::HeaderMap;
use rust_common::error::AppError;
use subtle::ConstantTimeEq;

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
