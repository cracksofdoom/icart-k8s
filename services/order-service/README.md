# order-service

Order owns the checkout saga and a local product name and price replica in `order_db`. Checkout reads only that replica, snapshots prices into order items, records `PENDING` and an outbox event, then returns 202. A background worker moves each order through stock reservation, payment, and stock commit. Payment failure releases stock and marks the order `CANCELLED`. State changes write an audit record and outbox event in the same transaction.

Configure `DATABASE_URL`, `JWT_SECRET`, `INTERNAL_TOKEN`, `INVENTORY_URL`, `PAYMENT_URL`, `KAFKA_BROKERS`, and optional `BIND_ADDR` (default `:3005`). Run `make migrate-up`, then `make run`.

The Kafka consumer applies `catalog.product.created.v1` and `catalog.product.updated.v1` to the local product replica, recording processed event IDs in the same transaction. The internal ingestion endpoint remains available for administrative repair. Local seeding waits for Kafka to update the replica. The service publishes order state events from its transactional outbox. Checkout requests never call catalog.

