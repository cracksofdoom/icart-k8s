# Notification API contract

The service has no business HTTP API. It consumes Kafka events.

| Interface | Name | Notes |
| --- | --- | --- |
| HTTP GET | `/healthz` | 200 when the process is up |
| HTTP GET | `/readyz` | 200, or 503 `database unavailable` |
| Kafka consume | `order-order-confirmed`, `order-order-cancelled`, `order-order-failed` | Group `icart-notification-v1` |
| Kafka produce | `notification-delivery-dead` | Source event after five failed attempts |

Event envelope: `{event_id, event_type, data:{order_id, email, phone}}`. Supported event types: `order.order.confirmed.v1`, `order.order.cancelled.v1`, `order.order.failed.v1`, `payment.payment.failed.v1`.
