# iCart e-commerce platform

This repository is being built in the 15 phases in [ECOMMERCE MICROSERVICES PROMPT.md](ECOMMERCE%20MICROSERVICES%20PROMPT.md). Phase 1 provides the local infrastructure: PostgreSQL, Redis and Kafka. Service code, event contracts, observability and deployment manifests arrive in their listed phases.

## Start local infrastructure

Requires Docker with Compose v2, Make, and Python 3. On macOS or Linux:

```sh
make setup
make up
make ps
```

`make setup` generates unique local passwords in `.env` and keeps an existing `.env` intact. `make up` starts the three containers and waits for their health checks. All ports bind to localhost. To inspect them:

```sh
make psql s=identity
make redis-cli
make logs s=kafka
```

Inside Compose, use `postgres:5432`, `redis:6379` and `kafka:29092`. On the host, use `localhost` and the ports in `.env`. Postgres creates one database and login per persistent service: `identity_db`/`identity_app`, `inventory_db`/`inventory_app`, `payment_db`/`payment_app`, `catalog_db`/`catalog_app`, `order_db`/`order_app`, and `notification_db`/`notification_app`. Cart uses Redis; the gateway has no database. Database passwords are in the local `.env`. The Postgres initialization script runs only when its volume is empty; after changing generated credentials, reset local data with `make clean` and `make up`.

`make down` stops containers and preserves data. `make clean` removes all three named volumes and their data.

## Pinned local images

| Component | Image |
| --- | --- |
| PostgreSQL | `postgres:16.16-trixie` |
| Redis | `redis:7.4.12-bookworm` |
| Apache Kafka | `apache/kafka:3.9.1` |

Kafka runs as one combined broker and controller in KRaft mode. Topic auto creation is disabled; phase 3 adds explicit topic creation. This Compose stack is for local development, not production. The full service stack, multi-architecture images, Kubernetes overlays, and CI are covered in later phases.

