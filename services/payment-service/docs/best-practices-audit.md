# Best practices audit

| Requirement | Status |
| --- | --- |
| Service-owned database and integer money | Pass |
| Idempotency key and hashed request fingerprint | Pass |
| Provider trait with mock implementation | Pass |
| Transactional result and outbox write | Pass |
| Audit record for payment attempts | Pass for completed attempts |
| Real provider and reconciliation | Fail: mock only |
| Kafka relay and inbox | Fail: pending |
| Compile-time SQLx checks | Fail: runtime queries pending offline metadata |
| Metrics and tracing | Fail: pending |

