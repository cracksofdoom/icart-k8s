use serde::Serialize;
use uuid::Uuid;

#[derive(Serialize)]
pub struct ReservationView {
    pub order_id: Uuid,
    pub status: &'static str,
}
