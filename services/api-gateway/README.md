# api-gateway

Single public entry point. Verifies the bearer JWT, applies a Redis token-bucket rate limit, and reverse-proxies to identity, cart, inventory, catalog and order. It strips and re-sets `X-User-ID` and `X-User-Role` so upstreams can trust them.

Configure `JWT_SECRET` (32 bytes or more), `REDIS_ADDR`, `IDENTITY_URL`, `CART_URL`, `INVENTORY_URL`, `CATALOG_URL` and `ORDER_URL`. Optional: `BIND_ADDR` (default `:3000`) and `ALLOWED_ORIGIN` (default `http://localhost:3000`). Run `make run`. `make test` runs the tests. The service has no database.

## Layout

- `src/proxy` forwards requests and holds one circuit breaker per upstream.
- `src/ratelimit` holds the Redis token bucket, which fails open.
- `src/http` holds request IDs, CORS and JWT auth middleware and the error body.
- `src/health` holds liveness and readiness (Redis ping).
- `crates/api-gateway-domain` holds pure rules: route table, public paths, admin paths, rate capacity, breaker state.
