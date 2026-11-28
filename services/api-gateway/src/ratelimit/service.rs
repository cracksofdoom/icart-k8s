use super::repository::Redis;
use api_gateway_domain::rate_capacity;
use std::time::{SystemTime, UNIX_EPOCH};

/// Returns whether the request may proceed. Fails open when Redis is unavailable.
pub async fn allow(redis: &Redis, host: &str, path: &str) -> bool {
    let capacity = rate_capacity(path);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or_default();
    let key = format!("gateway:ratelimit:{host}");
    match redis
        .take_token(&key, now, capacity, f64::from(capacity) / 60.0)
        .await
    {
        Ok(allowed) => allowed,
        Err(error) => {
            tracing::error!(%error,"rate limiter unavailable; allowing request");
            true
        }
    }
}
