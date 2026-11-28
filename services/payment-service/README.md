# Payment service

Payment owns payment intents in `payment_db`. Checkout uses MarzPay mobile money collections in Uganda. `POST /api/v1/payments/intents` requires `X-Internal-Token`, an `Idempotency-Key` (8–128 characters), and `{order_id, amount_minor, currency: "UGX", phone}`. The amount must be 500–10,000,000 UGX. The phone is normalized to `+2567XXXXXXXX`.

The first response can be `pending`. The order saga retries with the same key. Payment stores a UUID v4 merchant reference before calling MarzPay, looks up that reference on retries, and verifies terminal states against the collection details API. Only verified `succeeded` or `failed` states produce payment events. A provider outage leaves the intent pending for reconciliation.

Configuration: `DATABASE_URL`, `INTERNAL_TOKEN`, `MARZPAY_API_KEY`, `MARZPAY_API_SECRET`, optional `MARZPAY_BASE_URL` (default `https://wallet.wearemarz.com/api/v1`) and `BIND_ADDR` (default `0.0.0.0:3006`). Run `make migrate-up` before serving. The shared outbox relay publishes final payment events to Kafka.

MarzPay's published merchant API has no refund operation. `POST /api/v1/payments/{id}/refund` returns 503 and records no refund until a provider supported refund API is available. Manual refunds must be handled outside this service and reconciled with the provider.
