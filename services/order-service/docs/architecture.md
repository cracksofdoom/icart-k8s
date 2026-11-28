# Architecture

Order owns `orders`, `order_items`, `product_replica`, `audit_log`, and `outbox` in `order_db`. Checkout snapshots prices from the local replica in one transaction. A leased worker processes one saga step at a time and persists each state transition. Inventory and payment endpoints are idempotent, so a worker can retry after a crash. Catalog does not participate in the checkout request path.

