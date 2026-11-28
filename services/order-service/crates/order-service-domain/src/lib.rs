//! Pure order rules. No I/O and no framework types.

pub const CURRENCY: &str = "UGX";
pub const MIN_TOTAL_MINOR: i64 = 500;
pub const MAX_TOTAL_MINOR: i64 = 10_000_000;
pub const MAX_ITEMS: usize = 100;
pub const MAX_QUANTITY: i64 = 1_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OrderState {
    Pending,
    StockReserved,
    Paid,
    Confirmed,
    Cancelled,
    Failed,
}

impl OrderState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "PENDING",
            Self::StockReserved => "STOCK_RESERVED",
            Self::Paid => "PAID",
            Self::Confirmed => "CONFIRMED",
            Self::Cancelled => "CANCELLED",
            Self::Failed => "FAILED",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Some(match value {
            "PENDING" => Self::Pending,
            "STOCK_RESERVED" => Self::StockReserved,
            "PAID" => Self::Paid,
            "CONFIRMED" => Self::Confirmed,
            "CANCELLED" => Self::Cancelled,
            "FAILED" => Self::Failed,
            _ => return None,
        })
    }

    /// Outbox event type published when an order enters this state.
    pub fn event_type(self) -> String {
        format!("order.order.{}.v1", self.as_str().to_lowercase())
    }
}

pub fn valid_quantity(quantity: i64) -> bool {
    (1..=MAX_QUANTITY).contains(&quantity)
}

pub fn valid_total(currency: &str, total_minor: i64) -> bool {
    currency == CURRENCY && (MIN_TOTAL_MINOR..=MAX_TOTAL_MINOR).contains(&total_minor)
}

/// Normalizes a Ugandan mobile number to `+256XXXXXXXXX`.
pub fn normalize_phone(input: &str) -> Option<String> {
    if input.len() > 24 {
        return None;
    }
    let mut digits: String = input.chars().filter(|c| c.is_ascii_digit()).collect();
    if let Some(rest) = digits.strip_prefix("00") {
        digits = rest.to_owned();
    }
    if let Some(rest) = digits.strip_prefix("2560") {
        digits = format!("256{rest}");
    } else if let Some(rest) = digits.strip_prefix('0') {
        digits = format!("256{rest}");
    } else if !digits.starts_with("256") {
        digits = format!("256{digits}");
    }
    if digits.len() != 12 || !digits.starts_with("256") {
        return None;
    }
    let prefix = digits[3..6].parse::<u16>().ok()?;
    if !(760..=789).contains(&prefix)
        && !(310..=319).contains(&prefix)
        && !(390..=399).contains(&prefix)
        && !(700..=705).contains(&prefix)
        && !(750..=759).contains(&prefix)
    {
        return None;
    }
    Some(format!("+{digits}"))
}

pub fn valid_email(email: &str) -> bool {
    email.len() <= 254
        && !email.contains([' ', '\n', '\r', '<', '>'])
        && email.split_once('@').is_some_and(|(local, domain)| {
            !local.is_empty()
                && !domain.contains('@')
                && domain.contains('.')
                && !domain.starts_with('.')
                && !domain.ends_with('.')
        })
}

/// Maps `order.order.created.v1` to the Kafka topic `order-order-created`.
pub fn event_topic(event_type: &str) -> Option<String> {
    let parts: Vec<_> = event_type.split('.').collect();
    if parts.len() != 4 || parts[3] != "v1" {
        return None;
    }
    Some(parts[..3].join("-").replace('_', "-"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ugandan_phone() {
        assert_eq!(
            normalize_phone("0772 123 456"),
            Some("+256772123456".into())
        );
        assert!(normalize_phone("123").is_none());
    }

    #[test]
    fn email_rules() {
        assert!(valid_email("buyer@example.com"));
        assert!(!valid_email("buyer@@example.com"));
        assert!(!valid_email("@example.com"));
    }

    #[test]
    fn total_bounds() {
        assert!(valid_total("UGX", 500));
        assert!(!valid_total("UGX", 499));
        assert!(!valid_total("USD", 1_000));
    }

    #[test]
    fn state_round_trip() {
        assert_eq!(
            OrderState::parse("STOCK_RESERVED"),
            Some(OrderState::StockReserved)
        );
        assert_eq!(
            OrderState::StockReserved.event_type(),
            "order.order.stock_reserved.v1"
        );
        assert!(OrderState::parse("nope").is_none());
    }

    #[test]
    fn topic_mapping() {
        assert_eq!(
            event_topic("order.order.stock_reserved.v1").as_deref(),
            Some("order-order-stock-reserved")
        );
        assert!(event_topic("order.created").is_none());
    }
}
