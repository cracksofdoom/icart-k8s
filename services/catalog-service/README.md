# catalog-service

Catalog owns categories and products in `catalog_db`. Public reads support name search, category filtering and UUIDv7 cursor pagination (default 20, max 100). Redis caches individual product reads for a short randomized TTL; writes delete the cache entry. If Redis fails, reads use Postgres. Admin writes require a valid JWT with the admin role.

Configuration: `DATABASE_URL`, `REDIS_ADDR`, `JWT_SECRET`, optional `BIND_ADDR` (default `:3004`). Run migrations with `make migrate-up`, then `make run`.

| Method | Route | Access |
| --- | --- | --- |
| GET | `/api/v1/products` | Public |
| GET | `/api/v1/products/{id}` | Public |
| POST | `/api/v1/products` | Admin |
| PATCH | `/api/v1/products/{id}` | Admin |
| GET | `/api/v1/categories` | Public |
| POST | `/api/v1/categories` | Admin |

This first catalog slice does not publish events yet. The order replica cannot subscribe until product events and the Kafka adapter are added.

