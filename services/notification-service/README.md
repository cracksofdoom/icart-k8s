# Notification service

Consumes `order-order-confirmed`, `order-order-cancelled`, and `payment-payment-failed` Kafka topics. A local email provider logs deliveries and records each event ID in PostgreSQL so duplicate events are ignored. Delivery is retried five times with exponential backoff; failures are published to `notification-delivery-dead` before the source offset is committed. The dead letter topic requires operator inspection and replay.

Environment: `DATABASE_URL`, `KAFKA_BROKERS`, optional `BIND_ADDR` (default `:3007`). HTTP: `GET /healthz`, `GET /readyz` on port 3007. No external events are emitted, apart from the dead letter topic.

Run with `docker compose --env-file ../../.env up --build --wait` from this directory. Run migration with `docker compose --env-file ../../.env run --rm migrate`.
