//! Pure cart request types and quantity rules.

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Item {
    pub product_id: Uuid,
    pub quantity: u32,
}

#[derive(Debug, Deserialize, Validate)]
pub struct ItemRequest {
    pub product_id: Uuid,
    #[validate(range(min = 1, max = 100))]
    pub quantity: u32,
}

#[derive(Debug, Deserialize, Validate)]
pub struct MergeRequest {
    pub guest_id: Uuid,
}

#[derive(Debug, Deserialize, Validate)]
pub struct QuantityRequest {
    #[validate(range(min = 1, max = 100))]
    pub quantity: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_quantity() {
        assert!(
            ItemRequest {
                product_id: Uuid::nil(),
                quantity: 0
            }
            .validate()
            .is_err()
        );
    }
}
