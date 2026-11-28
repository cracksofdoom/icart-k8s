use super::{failure, request_id_of};
use crate::bootstrap::App;
use api_gateway_domain::{is_public, requires_admin, valid_claims};
use axum::{
    extract::{Request, State},
    http::{HeaderValue, StatusCode, header},
    middleware::Next,
    response::Response,
};
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use serde::Deserialize;
use std::{
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

pub struct Claims {
    pub sub: String,
    pub role: String,
}

#[derive(Deserialize)]
struct RawClaims {
    sub: String,
    role: String,
    exp: usize,
    iat: usize,
}

/// Verifies an HS256 JWT signature, expiry, issue time and role.
pub fn verify_hs256(token: &str, secret: &[u8]) -> Option<Claims> {
    let header = jsonwebtoken::decode_header(token).ok()?;
    if header.alg != Algorithm::HS256 || header.typ.as_deref() != Some("JWT") {
        return None;
    }
    let mut validation = Validation::new(Algorithm::HS256);
    validation.required_spec_claims.clear();
    let data =
        jsonwebtoken::decode::<RawClaims>(token, &DecodingKey::from_secret(secret), &validation)
            .ok()?;
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()?
        .as_secs() as i64;
    let c = data.claims;
    if c.sub.is_empty() || !valid_claims(&c.role, c.exp as i64, c.iat as i64, now) {
        return None;
    }
    Some(Claims {
        sub: c.sub,
        role: c.role,
    })
}

/// Strips spoofed identity headers, verifies the bearer token on protected
/// routes, and forwards the caller identity to upstreams.
pub async fn middleware(State(app): State<Arc<App>>, mut req: Request, next: Next) -> Response {
    let id = request_id_of(&req);
    req.headers_mut().remove("x-user-id");
    req.headers_mut().remove("x-user-role");
    let path = req.uri().path().to_owned();
    let has_guest = req
        .headers()
        .get("x-guest-id")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| !v.is_empty());
    if is_public(req.method().as_str(), &path, has_guest) {
        return next.run(req).await;
    }
    let token = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .map(|h| h.strip_prefix("Bearer ").unwrap_or(h))
        .unwrap_or("");
    let unauthorized = || {
        failure(
            StatusCode::UNAUTHORIZED,
            "UNAUTHORIZED",
            "valid bearer token required",
            &id,
        )
    };
    let Some(claims) = verify_hs256(token, &app.jwt_secret) else {
        return unauthorized();
    };
    if requires_admin(&path) && claims.role != "admin" {
        return failure(
            StatusCode::FORBIDDEN,
            "FORBIDDEN",
            "admin role required",
            &id,
        );
    }
    let (Ok(sub), Ok(role)) = (
        HeaderValue::from_str(&claims.sub),
        HeaderValue::from_str(&claims.role),
    ) else {
        return unauthorized();
    };
    req.headers_mut().insert("x-user-id", sub);
    req.headers_mut().insert("x-user-role", role);
    next.run(req).await
}
