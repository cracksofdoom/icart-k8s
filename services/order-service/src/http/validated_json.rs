use crate::http::{HttpError, fail};
use axum::{
    body::to_bytes,
    extract::{FromRequest, Request},
    http::StatusCode,
};
use serde::de::DeserializeOwned;

pub const MAX_BODY_BYTES: usize = 65_536;

/// JSON body extractor. Enforces the body size limit and returns the
/// service error envelope on malformed or unknown-field input.
pub struct ValidatedJson<T>(pub T);

impl<S, T> FromRequest<S> for ValidatedJson<T>
where
    S: Send + Sync,
    T: DeserializeOwned,
{
    type Rejection = HttpError;

    async fn from_request(req: Request, _state: &S) -> Result<Self, Self::Rejection> {
        let headers = req.headers().clone();
        let bad = |message: &'static str| {
            fail(
                StatusCode::BAD_REQUEST,
                "INVALID_REQUEST",
                message,
                &headers,
            )
        };
        let bytes = to_bytes(req.into_body(), MAX_BODY_BYTES)
            .await
            .map_err(|_| bad("invalid request body"))?;
        let value = serde_json::from_slice(&bytes).map_err(|_| bad("invalid JSON"))?;
        Ok(Self(value))
    }
}
