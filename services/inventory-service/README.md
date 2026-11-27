# inventory-service

Inventory owns stock and reservations in `inventory_db`. Reservation batches are atomic across products. Row locks prevent available stock from going below zero. Repeated reserve, release and commit calls for the same order are idempotent. State changes and their events are stored in the same database transaction through an outbox.

`POST /api/v1/inventory/stock` requires an admin JWT. Reservation endpoints require `X-Internal-Token`; they are intended for order service and are not routed through the public gateway. Configure `DATABASE_URL`, `JWT_SECRET`, `INTERNAL_TOKEN`, and optional `BIND_ADDR` (default `:3003`).

The outbox relay and Kafka consumer will be connected in the messaging phase. Until then, events remain durably queued in the outbox table.

