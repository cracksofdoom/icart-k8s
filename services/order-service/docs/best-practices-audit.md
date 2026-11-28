# Best practices audit

| Requirement | Status |
| --- | --- |
| Service-owned database and local product replica | Pass |
| Integer money and checked arithmetic | Pass |
| Idempotency key on order creation | Pass |
| Saga state transitions and compensation | Pass for payment failure |
| Audit and outbox in state transaction | Pass |
| Replica updated from catalog broker events | Fail: internal ingestion only |
| Kafka relay and consumer inbox | Fail: pending |
| Network timeouts and worker leases | Pass |
| Full crash recovery and reconciliation | Fail: pending |
| Metrics and tracing | Fail: pending |

