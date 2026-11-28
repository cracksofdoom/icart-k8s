//! Catalog data and validation rules, independent of HTTP and storage.
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Product {
    pub id: Uuid,
    pub category_id: Uuid,
    pub name: String,
    pub description: String,
    pub price_minor: i64,
    pub currency: String,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WriteProduct {
    pub category_id: Uuid,
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub price_minor: i64,
    pub currency: String,
}
impl WriteProduct {
    pub fn normalize(self, id: Uuid) -> Option<Product> {
        let name = self.name.trim().to_owned();
        if self.category_id.is_nil()
            || name.len() < 2
            || self.price_minor < 0
            || self.currency.len() != 3
        {
            return None;
        }
        Some(Product {
            id,
            category_id: self.category_id,
            name,
            description: self.description,
            price_minor: self.price_minor,
            currency: self.currency.to_uppercase(),
        })
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub id: Uuid,
    pub name: String,
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WriteCategory {
    pub name: String,
}
impl WriteCategory {
    pub fn normalize(self, id: Uuid) -> Option<Category> {
        let name = self.name.trim().to_owned();
        (name.len() >= 2).then_some(Category { id, name })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn product_rules() {
        let request = WriteProduct {
            category_id: Uuid::now_v7(),
            name: "  Item  ".into(),
            description: String::new(),
            price_minor: 500,
            currency: "ugx".into(),
        };
        let product = request.normalize(Uuid::now_v7()).expect("valid product");
        assert_eq!(product.name, "Item");
        assert_eq!(product.currency, "UGX");
    }

    #[test]
    fn rejects_invalid_product_and_category() {
        let request = WriteProduct {
            category_id: Uuid::nil(),
            name: "A".into(),
            description: String::new(),
            price_minor: -1,
            currency: "UGX".into(),
        };
        assert!(request.normalize(Uuid::now_v7()).is_none());
        assert!(
            WriteCategory { name: " ".into() }
                .normalize(Uuid::now_v7())
                .is_none()
        );
    }
}
