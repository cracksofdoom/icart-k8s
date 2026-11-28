use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CreateRequest {
    pub items: Vec<CreateItem>,
    pub phone: String,
    pub email: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CreateItem {
    pub product_id: Uuid,
    pub quantity: i64,
}

#[derive(Serialize)]
pub struct Item {
    pub product_id: Uuid,
    pub name: String,
    pub price_minor: i64,
    pub quantity: i64,
}

#[derive(Serialize)]
pub struct View {
    pub id: Uuid,
    pub user_id: Uuid,
    pub state: String,
    pub total_minor: i64,
    pub currency: String,
    pub items: Vec<Item>,
    pub phone: String,
    pub email: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReplicaProduct {
    pub product_id: Uuid,
    pub name: String,
    pub price_minor: i64,
    pub currency: String,
}
