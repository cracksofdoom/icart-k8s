# notification-service

Consumes `order-order-confirmed`, `order-order-cancelled`, and `order-order-failed`. Order events include the checkout email and phone. For each event, the service sends a plain text email over SMTP (STARTTLS on 587, implicit TLS on 465) and an SMS through the EgoSMS `SendSms` JSON API. Each channel has its own delivery record in PostgreSQL. A successful channel is skipped on event replay. Missing recipient addresses are recorded as `SKIPPED`, never `SENT`.

Delivery is retried five times with exponential backoff. After that, the source event is published to `notification-delivery-dead` for operator replay. SMTP and EgoSMS credentials must be configured for the respective channel to send. `SMTP_HOST`, `SMTP_PORT`, `SMTP_FROM`, and optionally `SMTP_USERNAME` and `SMTP_PASSWORD` configure email. `SMS_USERNAME`, `SMS_PASSWORD`, `SMS_SENDER_ID`, and optionally `SMS_API_URL` (defaults to the EgoSMS live API) configure SMS. `DATABASE_URL` and `KAFKA_BROKERS` are required. `BIND_ADDR` defaults to `:3007`.

HTTP: `GET /healthz` and `GET /readyz` on port 3007. SMTP and SMS providers do not offer a common idempotency key, so a process crash after a provider accepts a message but before the delivery row is stored may send that message again on replay.

Run `make migrate-up`, then `make run`. The service is implemented in Rust. `make test` runs its tests.

## Layout

- `src/notification` holds the feature: model, repository, service, sender (SMTP and EgoSMS) and the Kafka consumer.
- `src/health` holds liveness and readiness.
- `crates/notification-service-domain` holds pure rules: message content, phone normalization, backoff, topics.
- `migrations` holds forward-only SQL. `docs` holds architecture notes.
