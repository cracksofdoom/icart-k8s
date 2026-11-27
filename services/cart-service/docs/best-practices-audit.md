# Best practices audit

| Requirement | Status |
| --- | --- |
| Redis hash per cart with TTL | Pass |
| Atomic add and merge | Pass |
| JWT validation for user carts | Pass |
| Bounded connection pool | Pass |
| Guest token issuance | Fail: client supplies UUIDv4; server-issued guest secret pending |
| Request ID and tracing | Fail: pending |
| Prometheus metrics | Fail: pending |

