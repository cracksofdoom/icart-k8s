pub use catalog_service_domain::{Product, WriteProduct};
#[derive(serde::Serialize)]
pub struct Page {
    pub items: Vec<Product>,
    pub next_cursor: String,
}
