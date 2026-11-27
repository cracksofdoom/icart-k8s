# api-gateway

The gateway is the only public HTTP entry point. It validates HS256 access tokens, applies Redis token bucket rate limits, forwards request IDs, and proxies versioned routes to the owning service. A transport-level circuit breaker blocks repeated upstream failures for 15 seconds. The gateway does not own a database.

Configuration: `JWT_SECRET` (at least 32 bytes), `REDIS_ADDR`, `IDENTITY_URL`, `CART_URL`, `INVENTORY_URL`, `CATALOG_URL`, `ORDER_URL`, and optional `BIND_ADDR` (default `:3000`). `ALLOWED_ORIGIN` defaults to `http://localhost:3000`.

Routes: `/api/v1/auth/*` to identity, `/api/v1/products*` and `/api/v1/categories*` to catalog, `/api/v1/cart*` to cart, `/api/v1/orders*` to order, `/api/v1/inventory*` to inventory for admin only. `/healthz` is local liveness and `/readyz` checks Redis. Payment and notification services have no public proxy route.

