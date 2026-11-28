# iCart microservices

The platform has eight Rust services: identity, catalog, cart, inventory, order, payment, notification, and the API gateway. The inventory and payment outboxes use a Rust relay sidecar. `libs/rust-common` is the only shared library. PostgreSQL holds service data, Redis holds carts and cache entries, and Kafka carries domain events. See [the architecture prompt](ECOMMERCE%20MICROSERVICES%20PROMPT.md) for the intended full platform scope.

## Local development

Requires Docker Compose v2, Make, and Python 3. Run:

```sh
make setup
make up
make ps
make seed
ICART_TEST_PHONE=+256781230949 ICART_TEST_EMAIL=buyer@example.com make test-e2e
```

`make setup` creates a private `.env` with local credentials. `make up` builds the services, starts migrations, waits for health checks, and creates Kafka topics. The gateway listens at `http://localhost:3000`. `make seed` creates a local admin and sample products, then stores its credentials in gitignored `.seed.local.json`. `make test-e2e` initiates a real collection and requires MarzPay credentials, a test phone, and a unique test email. `make down` preserves data; `make clean` removes local volumes and data.

Use `make logs s=order-service`, `make psql s=order`, and `make redis-cli` for inspection. `make topics` safely creates missing Kafka topics. Topic names use hyphens; event types in payloads and schemas retain their dotted names. The order catalog consumer still accepts former dotted catalog topics. `make build`, `make test`, and `make lint` check the local service code.

`make test-contracts` checks stored outbox events against the required fields, types, formats and constraints in the 14 versioned JSON Schemas in `contracts/events`. CI runs lint and tests on pull requests; pushes to `main` also build the Compose stack, check contracts, and report image findings from Trivy. Live checkout is run manually with provider credentials.

## Kubernetes

`deploy/k8s/base` contains application resources; `deploy/k8s/infra` contains local PostgreSQL, Redis, and Kafka. The dev overlay includes local infrastructure. The prod overlay expects managed equivalents exposed with the DNS names `postgres`, `redis`, and `kafka`, plus a real image registry in its image transforms. Update those values before deploying production.

Run `make k8s-validate` or `make k8s-validate K8S_ENV=prod` without a cluster. For a local kind cluster, install kind and run:

```sh
make k8s-dev-up
make k8s-secret-apply
make images
make k8s-load-images
make k8s-apply
make k8s-status
make k8s-smoke
```

The root Makefile also provides context, diff, pod, service, event, HPA, PDB, job, log, describe, rollout, restart, scale, port forward, secret, and delete targets. Set `K8S_CONTEXT`, `K8S_ENV`, `K8S_NAMESPACE`, and `K8S_SERVICE` as needed. Kubernetes operations target the named context explicitly. The dev overlay was deployed to the local `kind-icart` cluster, and `make k8s-smoke` passed confirmed and cancelled checkout through its gateway. The dev setup installs Metrics Server for HPA CPU readings. The production overlay has only been rendered offline.

## Current limits

The order replica consumes catalog product events, and local seeding waits for each replica update before checkout. Catalog and order relay their transactional outboxes directly; inventory and payment use the shared outbox relay container. Payments use MarzPay mobile money collections, and notifications send through SMTP and EgoSMS with a dead letter topic. Provider credentials are configured through the environment. The production overlay needs managed service configuration and an image registry before production deployment.
