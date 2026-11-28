//! Pure notification rules. No I/O and no framework types.

use std::time::Duration;

pub const CONSUMER_GROUP: &str = "icart-notification-v1";
pub const TOPICS: [&str; 3] = [
    "order-order-confirmed",
    "order-order-cancelled",
    "order-order-failed",
];
pub const DEAD_LETTER_TOPIC: &str = "notification-delivery-dead";
pub const MAX_ATTEMPTS: u32 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Channel {
    Email,
    Sms,
}

impl Channel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Email => "email",
            Self::Sms => "sms",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeliveryStatus {
    Sent,
    Skipped,
    Dead,
}

impl DeliveryStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Sent => "SENT",
            Self::Skipped => "SKIPPED",
            Self::Dead => "DEAD",
        }
    }

    /// A channel in one of these states is not retried on replay.
    pub fn is_final(status: &str) -> bool {
        status == Self::Sent.as_str() || status == Self::Skipped.as_str()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Message {
    pub title: &'static str,
    pub body: String,
}

/// Builds the message for an event type. Returns `None` for unsupported events.
pub fn content(event_type: &str, order_id: &str) -> Option<Message> {
    let (title, body) = match event_type {
        "order.order.confirmed.v1" => (
            "Order confirmed",
            format!("Your order {order_id} has been confirmed."),
        ),
        "order.order.cancelled.v1" => (
            "Order cancelled",
            format!("Your order {order_id} was cancelled."),
        ),
        "order.order.failed.v1" => (
            "Order could not be completed",
            format!("Your order {order_id} could not be completed."),
        ),
        "payment.payment.failed.v1" => (
            "Payment failed",
            format!("Payment for order {order_id} failed. Please check your payment method."),
        ),
        _ => return None,
    };
    Some(Message { title, body })
}

/// Normalizes a Ugandan number to the `256XXXXXXXXX` form EgoSMS expects.
pub fn normalize_sms_number(raw: &str) -> Option<String> {
    let mut digits: String = raw.chars().filter(char::is_ascii_digit).collect();
    if let Some(rest) = digits.strip_prefix("00") {
        digits = rest.to_owned();
    }
    if let Some(rest) = digits.strip_prefix("0256") {
        digits = format!("256{rest}");
    }
    if let Some(rest) = digits.strip_prefix("2560") {
        digits = format!("256{rest}");
    } else if let Some(rest) = digits.strip_prefix('0') {
        digits = format!("256{rest}");
    } else if !digits.starts_with("256") {
        digits = format!("256{digits}");
    }
    (digits.len() == 12 && digits.starts_with("256")).then_some(digits)
}

/// SMS endpoints must use HTTPS. Loopback HTTP is allowed for tests.
pub fn valid_sms_url(url: &str) -> bool {
    url.starts_with("https://")
        || url.starts_with("http://127.0.0.1:")
        || url.starts_with("http://localhost:")
}

/// Delay after a failed attempt: 1s, 2s, 4s, 8s.
pub fn backoff(attempt: u32) -> Duration {
    Duration::from_secs(1u64 << attempt.saturating_sub(1).min(16))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn supported_events_render() {
        let m = content("order.order.confirmed.v1", "abc").unwrap();
        assert_eq!(m.title, "Order confirmed");
        assert_eq!(m.body, "Your order abc has been confirmed.");
        assert!(content("order.order.created.v1", "abc").is_none());
    }

    #[test]
    fn sms_number_forms() {
        assert_eq!(
            normalize_sms_number("+256781230949").as_deref(),
            Some("256781230949")
        );
        assert_eq!(
            normalize_sms_number("0781230949").as_deref(),
            Some("256781230949")
        );
        assert_eq!(
            normalize_sms_number("0256781230949").as_deref(),
            Some("256781230949")
        );
        assert!(normalize_sms_number("123").is_none());
    }

    #[test]
    fn sms_url_rules() {
        assert!(valid_sms_url("https://www.egosms.co/api/v1/json/"));
        assert!(valid_sms_url("http://127.0.0.1:8080"));
        assert!(!valid_sms_url("http://example.com"));
    }

    #[test]
    fn backoff_doubles() {
        assert_eq!(backoff(1), Duration::from_secs(1));
        assert_eq!(backoff(4), Duration::from_secs(8));
    }

    #[test]
    fn final_statuses() {
        assert!(DeliveryStatus::is_final("SENT"));
        assert!(DeliveryStatus::is_final("SKIPPED"));
        assert!(!DeliveryStatus::is_final("DEAD"));
    }
}
