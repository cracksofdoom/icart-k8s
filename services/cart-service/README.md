# cart-service

Cart owns ephemeral carts in Redis hashes with a seven-day TTL refreshed on write. A cart is addressed by a validated bearer JWT (`cart:user:<id>`) or an opaque guest ID (`cart:guest:<id>`). It supports read, add, set quantity, remove, clear and guest-to-user merge. Product IDs are references only; prices are not trusted from the cart.

Configuration: `REDIS_URL`, `JWT_SECRET`, and optional `BIND_ADDR` (default `:3002`). `make run` starts the standalone service with Redis. There is no SQL migration or broker event for this service.

