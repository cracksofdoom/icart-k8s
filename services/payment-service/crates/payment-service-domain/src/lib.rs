//! Payment request types and minor-unit money rules.

use serde::{Deserialize, Serialize};
use uuid::Uuid;
use validator::Validate;

#[derive(Debug, Deserialize, Validate)]
pub struct ChargeRequest {
    pub order_id: Uuid,
    pub phone: String,
    #[validate(range(min = 1))]
    pub amount_minor: i64,
    #[validate(length(equal = 3))]
    pub currency: String,
}

#[derive(Debug, Serialize)]
pub struct PaymentView {
    pub id: Uuid,
    pub order_id: Uuid,
    pub amount_minor: i64,
    pub currency: String,
    pub status: String,
}

#[derive(Debug, Serialize)]
pub struct RefundView {
    pub id: Uuid,
    pub payment_id: Uuid,
    pub status: String,
}
