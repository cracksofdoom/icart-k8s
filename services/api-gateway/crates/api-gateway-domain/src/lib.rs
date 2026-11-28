//! Pure gateway rules. No I/O and no framework types.

use std::time::{Duration, Instant};

pub const BODY_LIMIT_BYTES: usize = 1 << 20;
pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(12);
pub const BREAKER_THRESHOLD: u32 = 3;
pub const BREAKER_OPEN_FOR: Duration = Duration::from_secs(15);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Upstream {
    Identity,
    Cart,
    Inventory,
    Catalog,
    Order,
}

impl Upstream {
    pub const ALL: [Upstream; 5] = [
        Self::Identity,
        Self::Cart,
        Self::Inventory,
        Self::Catalog,
        Self::Order,
    ];

    pub fn index(self) -> usize {
        self as usize
    }
}

fn under(path: &str, prefix: &str) -> bool {
    path == prefix
        || path
            .strip_prefix(prefix)
            .is_some_and(|r| r.starts_with('/'))
}

/// Maps a request path to the service that owns it.
pub fn route(path: &str) -> Option<Upstream> {
    if path.starts_with("/api/v1/auth/") {
        return Some(Upstream::Identity);
    }
    const OWNED: [(&str, Upstream); 5] = [
        ("/api/v1/cart", Upstream::Cart),
        ("/api/v1/inventory", Upstream::Inventory),
        ("/api/v1/products", Upstream::Catalog),
        ("/api/v1/categories", Upstream::Catalog),
        ("/api/v1/orders", Upstream::Order),
    ];
    OWNED
        .iter()
        .find(|(prefix, _)| under(path, prefix))
        .map(|(_, upstream)| *upstream)
}

/// Requests that skip bearer-token verification.
pub fn is_public(method: &str, path: &str, has_guest_id: bool) -> bool {
    method == "OPTIONS"
        || path == "/healthz"
        || path == "/readyz"
        || path.starts_with("/api/v1/auth/")
        || (path.starts_with("/api/v1/cart") && path != "/api/v1/cart/merge" && has_guest_id)
        || (method == "GET"
            && (path.starts_with("/api/v1/products") || path.starts_with("/api/v1/categories")))
}

pub fn requires_admin(path: &str) -> bool {
    path.starts_with("/api/v1/inventory")
}

pub fn valid_claims(role: &str, exp: i64, iat: i64, now: i64) -> bool {
    matches!(role, "customer" | "admin") && exp > now && iat <= now + 60
}

/// Token bucket capacity per minute for a path.
pub fn rate_capacity(path: &str) -> u32 {
    if path == "/api/v1/auth/signin" || path == "/api/v1/auth/signup" {
        30
    } else {
        60
    }
}

/// Opens after `BREAKER_THRESHOLD` consecutive failures and stays open
/// for `BREAKER_OPEN_FOR`.
#[derive(Default)]
pub struct Breaker {
    failures: u32,
    open_until: Option<Instant>,
}

impl Breaker {
    pub fn allow(&self, now: Instant) -> bool {
        self.open_until.is_none_or(|until| now >= until)
    }

    pub fn record(&mut self, now: Instant, success: bool) {
        if success {
            self.failures = 0;
            return;
        }
        self.failures += 1;
        if self.failures >= BREAKER_THRESHOLD {
            self.open_until = Some(now + BREAKER_OPEN_FOR);
            self.failures = 0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routes() {
        assert_eq!(route("/api/v1/auth/signin"), Some(Upstream::Identity));
        assert_eq!(route("/api/v1/auth"), None);
        assert_eq!(route("/api/v1/cart"), Some(Upstream::Cart));
        assert_eq!(route("/api/v1/cart/merge"), Some(Upstream::Cart));
        assert_eq!(route("/api/v1/cartx"), None);
        assert_eq!(route("/api/v1/categories/1"), Some(Upstream::Catalog));
        assert_eq!(route("/api/v1/orders/abc"), Some(Upstream::Order));
        assert_eq!(route("/api/v1/payments"), None);
    }

    #[test]
    fn public_paths() {
        assert!(is_public("POST", "/api/v1/auth/signin", false));
        assert!(is_public("GET", "/api/v1/products/1", false));
        assert!(!is_public("POST", "/api/v1/products", false));
        assert!(is_public("POST", "/api/v1/cart/items", true));
        assert!(!is_public("POST", "/api/v1/cart/merge", true));
        assert!(!is_public("POST", "/api/v1/cart/items", false));
        assert!(is_public("OPTIONS", "/api/v1/orders", false));
    }

    #[test]
    fn claims() {
        assert!(valid_claims("admin", 200, 100, 150));
        assert!(!valid_claims("guest", 200, 100, 150));
        assert!(!valid_claims("admin", 150, 100, 150));
        assert!(!valid_claims("admin", 200, 300, 150));
    }

    #[test]
    fn capacity() {
        assert_eq!(rate_capacity("/api/v1/auth/signin"), 30);
        assert_eq!(rate_capacity("/api/v1/orders"), 60);
    }

    #[test]
    fn breaker_opens_after_three_failures_then_recovers() {
        let t0 = Instant::now();
        let mut b = Breaker::default();
        b.record(t0, false);
        b.record(t0, false);
        assert!(b.allow(t0));
        b.record(t0, false);
        assert!(!b.allow(t0));
        assert!(b.allow(t0 + BREAKER_OPEN_FOR));
        b.record(t0, true);
        b.record(t0, false);
        assert!(b.allow(t0 + BREAKER_OPEN_FOR));
    }
}
