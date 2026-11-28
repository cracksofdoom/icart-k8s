# outbox-relay

Rust sidecar for the inventory and payment transactional outboxes. It selects one unpublished row with `FOR UPDATE SKIP LOCKED`, publishes the existing JSON envelope to the event type's Kafka topic with all acknowledgements, and marks the row published in the same database transaction. A failed publish leaves the row for retry.

Set `DATABASE_URL` and `KAFKA_BROKERS`. Run `cargo test --locked` for the topic mapping check.
