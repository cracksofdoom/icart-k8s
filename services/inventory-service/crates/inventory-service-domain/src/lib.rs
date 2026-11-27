//! Pure stock and reservation request types.

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize, Validate)]
pub struct ReserveItem {
    pub product_id: Uuid,
    #[validate(range(min = 1, max = 1000000))]
    pub quantity: i64,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ReserveRequest {
    pub order_id: Uuid,
    #[validate(length(min = 1, max = 100))]
    pub items: Vec<ReserveItem>,
}

#[derive(Debug, Deserialize, Validate)]
pub struct StockRequest {
    pub product_id: Uuid,
    #[validate(range(min = 0))]
    pub on_hand: i64,
}

#[derive(Debug, Serialize)]
pub struct StockView {
    pub product_id: Uuid,
    pub on_hand: i64,
    pub reserved: i64,
    pub available: i64,
}

pub fn available(on_hand: i64, reserved: i64) -> Option<i64> {
    on_hand.checked_sub(reserved).filter(|value| *value >= 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn available_never_goes_negative() {
        assert_eq!(available(3, 2), Some(1));
        assert_eq!(available(2, 3), None);
    }
}

