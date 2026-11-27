use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EventEnvelope {
    pub event_id: Uuid,
    pub event_type: String,
    pub occurred_at: String,
    pub producer: String,
    pub correlation_id: Uuid,
    pub trace_context: Option<String>,
    pub data: serde_json::Value,
}

/// Publishing is implemented by a broker adapter in each service bootstrap.
pub trait EventBus: Send + Sync {
    type Error: std::error::Error + Send + Sync + 'static;

    fn publish(
        &self,
        topic: &str,
        key: &str,
        event: &EventEnvelope,
    ) -> impl Future<Output = Result<(), Self::Error>> + Send;
}
