use crate::{
    bootstrap::App,
    http::{HttpError, fail},
};
use axum::{
    extract::FromRequestParts,
    http::{HeaderMap, StatusCode, request::Parts},
};
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use serde::Deserialize;
use std::sync::Arc;
use subtle::ConstantTimeEq;
use uuid::Uuid;

pub struct AuthUser {
    pub id: Uuid,
    pub role: String,
}

impl AuthUser {
    pub fn is_admin(&self) -> bool {
        self.role == "admin"
    }
}

/// Marks a request that carries a valid `X-Internal-Token`.
pub struct InternalCaller;

#[derive(Deserialize)]
struct Claims {
    sub: String,
    role: String,
    exp: usize,
    iat: usize,
}

fn unauthorized(headers: &HeaderMap, message: &'static str) -> HttpError {
    fail(StatusCode::UNAUTHORIZED, "UNAUTHORIZED", message, headers)
}

fn authenticate(headers: &HeaderMap, secret: &str) -> Result<AuthUser, HttpError> {
    const REQUIRED: &str = "valid bearer token required";
    let token = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
        .unwrap_or("");
    let mut validation = Validation::new(Algorithm::HS256);
    validation.required_spec_claims.clear();
    let header = jsonwebtoken::decode_header(token).map_err(|_| unauthorized(headers, REQUIRED))?;
    if header.alg != Algorithm::HS256 || header.typ.as_deref() != Some("JWT") {
        return Err(unauthorized(headers, REQUIRED));
    }
    let data = jsonwebtoken::decode::<Claims>(
        token,
        &DecodingKey::from_secret(secret.as_bytes()),
        &validation,
    )
    .map_err(|_| unauthorized(headers, REQUIRED))?;
    let now = time::OffsetDateTime::now_utc().unix_timestamp();
    if !matches!(data.claims.role.as_str(), "customer" | "admin")
        || data.claims.exp as i64 <= now
        || data.claims.iat as i64 > now + 60
    {
        return Err(unauthorized(headers, REQUIRED));
    }
    let id =
        Uuid::parse_str(&data.claims.sub).map_err(|_| unauthorized(headers, "invalid subject"))?;
    Ok(AuthUser {
        id,
        role: data.claims.role,
    })
}

impl FromRequestParts<Arc<App>> for AuthUser {
    type Rejection = HttpError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<App>,
    ) -> Result<Self, Self::Rejection> {
        authenticate(&parts.headers, &state.jwt_secret)
    }
}

impl FromRequestParts<Arc<App>> for InternalCaller {
    type Rejection = HttpError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &Arc<App>,
    ) -> Result<Self, Self::Rejection> {
        let ok = parts
            .headers
            .get("x-internal-token")
            .and_then(|v| v.to_str().ok())
            .is_some_and(|value| {
                value
                    .as_bytes()
                    .ct_eq(state.internal_token.as_bytes())
                    .unwrap_u8()
                    == 1
            });
        if ok {
            Ok(Self)
        } else {
            Err(unauthorized(&parts.headers, "internal token required"))
        }
    }
}
