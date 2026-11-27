# iCart microservices

Eight services run behind the API gateway: identity, catalog, cart, inventory, order, payment, notification, and the gateway itself. PostgreSQL holds service data, Redis holds carts and cache entries, and Kafka carries domain events. See [the architecture prompt](ECOMMERCE%20MICROSERVICES%20PROMPT.md) for the intended full platform scope.

## Local development

Requires Docker Compose v2, Make, and Python 3. Run:

```sh
make setup
make up
make ps
make seed
make test-e2e
```

`make setup` creates a private `.env` with local credentials. `make up` builds the services, starts migrations, waits for health checks, and creates Kafka topics. The gateway listens at `http://localhost:3000`. `make seed` creates a local admin and sample products, then stores its credentials in gitignored `.seed.local.json`; `make test-e2e` exercises confirmed and cancelled checkout through the gateway. `make down` preserves data; `make clean` removes local volumes and data.

Use `make logs s=order-service`, `make psql s=order`, and `make redis-cli` for inspection. `make topics` safely creates missing Kafka topics. `make build`, `make test`, and `make lint` check the local service code.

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
```

The root Makefile also provides context, diff, pod, service, event, HPA, PDB, job, log, describe, rollout, restart, scale, port forward, secret, and delete targets. Set `K8S_CONTEXT`, `K8S_ENV`, `K8S_NAMESPACE`, and `K8S_SERVICE` as needed. Kubernetes operations target the named context explicitly. The deployment manifests have not been tested against a live cluster in this workspace.

## Current limits

The order replica consumes catalog product events, while the local seed also pushes product snapshots through an internal endpoint to make a fresh checkout deterministic. The catalog and order services relay transactional outboxes. Inventory and payment write outbox events but do not yet relay them to Kafka. Notifications use a logging stub provider and a dead letter topic. The production overlay needs managed service configuration, network policies, and an image registry before production deployment.
