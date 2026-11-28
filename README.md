# iCart microservices

iCart is an ecommerce platform with eight Rust services: identity, catalog, cart, inventory, order, payment, notification, and the API gateway. PostgreSQL stores service data, Redis supports carts and catalog caching, and Kafka carries domain events. Inventory and payment publish events through a Rust outbox relay sidecar. The only shared library is [`libs/rust-common`](libs/rust-common).

## Repository layout

| Path | Purpose |
| --- | --- |
| [`services/`](services/) | The eight services and the `outbox-relay` sidecar, each with its own Cargo project and Dockerfile |
| [`libs/rust-common/`](libs/rust-common/) | Shared Rust HTTP, error, and event types |
| [`contracts/events/`](contracts/events/) | Versioned event schemas and Kafka topic names |
| [`deploy/k8s/`](deploy/k8s/) | Kubernetes base manifests and dev/prod overlays |
| [`scripts/`](scripts/) | Local setup, seeding, topic creation, and verification |

Catalog publishes product events that order consumes to maintain a local product replica. Order owns the checkout saga. Catalog and order relay their own transactional outboxes; inventory and payment use the `outbox-relay` sidecar.

## Run locally

You need Docker Compose v2, Make, and Python 3. To build and test Rust code outside Docker, install the Rust 1.99.1 toolchain with Cargo, rustfmt, and Clippy. The root Makefile adds `~/.cargo/bin` to `PATH`, so these commands also work when your terminal has not added that directory.

```sh
make setup
make up
make ps
make seed
```

`make setup` creates a gitignored `.env` with local credentials. `make up` builds the images, runs database migrations, waits for service health checks, and creates Kafka topics. The gateway listens at `http://localhost:3000`. `make seed` creates a local admin and sample products, then writes credentials to gitignored `.seed.local.json`.

Use `make logs s=order-service`, `make psql s=order`, or `make redis-cli` to inspect the running stack. `make down` stops containers and preserves data. **`make clean` removes local volumes and data.**

## Verify changes

```sh
make build
make test
make lint
```

`make build` and `make test` cover every Rust service and the relay. `make lint` runs rustfmt checks and Clippy with warnings denied. To work on one service, use `make build-svc s=catalog-service` or run Cargo from its directory. `make test-contracts` validates stored outbox events against the 14 versioned JSON Schemas in `contracts/events`; it requires the Compose stack. CI runs lint and tests on pull requests. Pushes to `main` also build the Compose stack, seed it, check event contracts, and scan images.

An end-to-end checkout starts a real MarzPay collection. After configuring `MARZPAY_API_KEY` and `MARZPAY_API_SECRET` in `.env`, provide a test phone and a unique email:

```sh
ICART_TEST_PHONE=+256781230949 ICART_TEST_EMAIL=buyer@example.com make test-e2e
```

## Kubernetes

`deploy/k8s/base` contains application resources. The dev overlay includes local PostgreSQL, Redis, and Kafka; the prod overlay expects managed services reachable as `postgres`, `redis`, and `kafka`, plus a configured image registry.

Validate an overlay without a cluster with `make k8s-validate` or `make k8s-validate K8S_ENV=prod`. For a local kind cluster, install kind and kubectl, then run:

```sh
make k8s-dev-up
make k8s-secret-apply
make images
make k8s-load-images
make k8s-apply
make k8s-status
make k8s-smoke
```

The Kubernetes targets use `K8S_CONTEXT`, `K8S_ENV`, `K8S_NAMESPACE`, and `K8S_SERVICE` to select where they operate. See [`deploy/k8s/README.md`](deploy/k8s/README.md) for the remaining commands.

## Current limits

Payment collection depends on MarzPay credentials. Notifications use SMTP and EgoSMS and have a dead letter topic. The production Kubernetes overlay still needs managed service configuration and a real image registry before deployment.
