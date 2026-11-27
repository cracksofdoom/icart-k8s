# Gateway API contract

The gateway forwards the versioned routes documented by each owning service. It handles `GET /healthz` and `GET /readyz` locally. It responds with `401 UNAUTHORIZED` for a missing or invalid bearer token, `403 FORBIDDEN` for non-admin inventory access, `429 RATE_LIMITED` when the Redis token bucket is empty, and `503 UPSTREAM_UNAVAILABLE` when an upstream fails or its circuit is open. Each error contains `code`, `message`, and `request_id`.

