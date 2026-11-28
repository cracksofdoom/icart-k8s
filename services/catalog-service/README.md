# catalog-service

Catalog owns categories and products in `catalog_db`. Public reads support name search, category filtering and UUIDv7 cursor pagination (default 20, max 100). Redis caches individual product reads for a short randomized TTL; writes delete the cache entry. If Redis fails, reads use Postgres. Admin writes require a valid JWT with the admin role.

Configuration: `DATABASE_URL`, `REDIS_ADDR`, `JWT_SECRET`, `KAFKA_BROKERS`, optional `BIND_ADDR` (default `:3004`). Run migrations with `make migrate-up`, then `make run`.

| Method | Route | Access |
| --- | --- | --- |
| GET | `/api/v1/products` | Public |
| GET | `/api/v1/products/{id}` | Public |
| POST | `/api/v1/products` | Admin |
| PATCH | `/api/v1/products/{id}` | Admin |
| GET | `/api/v1/categories` | Public |
| POST | `/api/v1/categories` | Admin |

Product writes insert `catalog.product.created.v1` or `catalog.product.updated.v1` into the transactional outbox. A background relay publishes them to Kafka. Order consumes these events to update its product replica.


The Rust service uses a pure domain crate and separate category, product, health, HTTP, migration, and outbox modules. Run `cargo test --locked --workspace` for tests.
