use cart_service_domain::Item;
use serde::Serialize;

#[derive(Serialize)]
pub struct CartView {
    pub items: Vec<Item>,
}
