# order-service

Order owns the checkout saga and a local product name and price replica in `order_db`. Checkout reads only that replica, snapshots prices into order items, records `PENDING` and an outbox event, then returns 202. A background worker moves each order through stock reservation, payment, and stock commit. Payment failure releases stock and marks the order `CANCELLED`. State changes write an audit record and outbox event in the same transaction.

Configure `DATABASE_URL`, `JWT_SECRET`, `INTERNAL_TOKEN`, `INVENTORY_URL`, `PAYMENT_URL`, and optional `BIND_ADDR` (default `:3005`). Run `make migrate-up`, then `make run`.

The internal replica ingestion endpoint currently accepts product snapshots. A Kafka consumer is needed to keep it current from catalog events. Checkout requests never call catalog.

