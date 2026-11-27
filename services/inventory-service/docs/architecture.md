# Architecture

Inventory owns `stock`, `reservation_batches`, `reservations`, and `outbox` in `inventory_db`. Reserve locks stock rows in sorted product order inside one transaction, then records a stock event in the same transaction. Release and commit lock the reservation batch and update stock atomically. The outbox relay will publish to Kafka in the messaging phase. Order service owns the saga orchestration; inventory only performs local reservation transitions.

