use uuid::Uuid;

pub trait PaymentProvider: Send + Sync {
    async fn charge(
        &self,
        order_id: Uuid,
        amount_minor: i64,
        currency: &str,
        idempotency_key: &str,
    ) -> Result<Option<String>, &'static str>;
    async fn refund(&self, payment_id: Uuid, provider_ref: &str) -> Result<(), &'static str>;
}

pub struct MockProvider;

impl PaymentProvider for MockProvider {
    async fn charge(
        &self,
        order_id: Uuid,
        amount_minor: i64,
        _currency: &str,
        _idempotency_key: &str,
    ) -> Result<Option<String>, &'static str> {
        if amount_minor > 1_000_000 {
            return Ok(None);
        }
        Ok(Some(format!("mock-{order_id}")))
    }

    async fn refund(&self, _payment_id: Uuid, _provider_ref: &str) -> Result<(), &'static str> {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn mock_provider_declines_high_amounts() {
        let order_id = Uuid::now_v7();
        assert!(
            MockProvider
                .charge(order_id, 1_000_001, "USD", "test-key")
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            MockProvider
                .charge(order_id, 1_000_000, "USD", "test-key")
                .await
                .unwrap()
                .is_some()
        );
    }
}
