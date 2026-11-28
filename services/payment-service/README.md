# payment-service

Payment owns payment intents and refunds in `payment_db`. It requires an internal token and an `Idempotency-Key` on charges. A mock provider is behind a trait; charges above 1,000,000 minor units are declined so the checkout compensation path can be tested. Payment attempts and state events are recorded in the database, with events written to the transactional outbox.

Configuration: `DATABASE_URL`, `INTERNAL_TOKEN`, and optional `BIND_ADDR` (default `:3006`). Run `make migrate-up` before serving. The mock provider is for local development only and must be replaced before real money is processed.

The shared outbox relay publishes `payment.payment.succeeded.v1`, `payment.payment.failed.v1`, and `payment.refund.succeeded.v1` to Kafka. It requires `DATABASE_URL` and `KAFKA_BROKERS` and runs beside the payment API in Compose and Kubernetes.

