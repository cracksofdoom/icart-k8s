use payment_service_domain::PaymentView;
use sqlx::FromRow;
use uuid::Uuid;

#[derive(FromRow)]
pub struct PaymentRow {
    pub id: Uuid,
    pub order_id: Uuid,
    pub idempotency_key: String,
    pub request_hash: Vec<u8>,
    pub amount_minor: i64,
    pub currency: String,
    pub status: String,
    pub request_ref: Option<Uuid>,
    pub provider_ref: Option<String>,
    pub phone: Option<String>,
}

impl From<PaymentRow> for PaymentView {
    fn from(row: PaymentRow) -> Self {
        Self {
            id: row.id,
            order_id: row.order_id,
            amount_minor: row.amount_minor,
            currency: row.currency,
            status: row.status,
        }
    }
}
