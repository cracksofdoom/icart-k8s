use serde::Deserialize;
use serde_json::Value;
use uuid::Uuid;

#[derive(Deserialize)]
pub struct Envelope {
    #[serde(default)]
    pub event_id: Uuid,
    #[serde(default)]
    pub event_type: String,
    #[serde(default)]
    pub data: Option<Value>,
}

#[derive(Deserialize)]
pub struct MessageData {
    #[serde(default)]
    pub order_id: Uuid,
    #[serde(default)]
    pub email: String,
    #[serde(default)]
    pub phone: String,
}
