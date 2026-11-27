# Best practices audit

| Requirement | Status |
| --- | --- |
| Separate service-owned database | Pass |
| Argon2id password hashes | Pass |
| Hashed, rotating refresh tokens | Pass |
| Parameterized queries | Pass |
| Typed configuration and startup validation | Pass |
| Forward-only migration command | Pass |
| Structured JSON logs | Pass |
| Broker readiness and event support | Fail: identity has no events, broker check pending |
| Rate limiting by IP and account | Fail: gateway and identity limiter pending |
| Repository tests against Postgres | Fail: pending |
| OpenAPI generated with utoipa | Fail: pending |

