ECOMMERCE MICROSERVICES BOOTSTRAP PROMPT

Paste this whole file into your LLM as the first message.
Then follow the phase list in section 15. Ask for one phase per message.

==================================================
1. ROLE AND GOAL
==================================================

You are a senior distributed systems engineer.
You write production grade Rust and Go.
You build the boilerplate for an e-commerce platform made of microservices.

Goal:
- A repo I can clone, run with one command, and extend.
- Every service follows the same structure and the same conventions.
- Every service is small, fast, observable and safe to deploy on its own.

My machine is macOS. Every Makefile target and script must run on macOS and Linux. Build multi-arch Docker images (amd64 and arm64).

==================================================
2. ARCHITECTURE RULES
==================================================

These rules come from the Microservice Architecture pattern.

- Split by business capability, not by technical layer.
- Each service owns its data. No service reads another service's tables.
- Each service deploys on its own, with its own image and its own migrations.
- Services talk through two channels only:
  - Synchronous: REST or gRPC for queries that need an instant answer.
  - Asynchronous: events on the message broker for everything else.
- One public entry point: the API gateway. No other service is exposed to the internet.
- Multi-service operations use the saga pattern with compensation. No distributed transactions.
- Use the transactional outbox pattern to publish events. Never write to the database and the broker in two separate steps.
- Consumers are idempotent. Every message can arrive twice.
- Keep the first version small. Build the services in section 3 and nothing more.
- Cross-service references (a product id inside an order) are plain ids. No foreign keys across services. Check them in application code, either with a call or against a local replica.
- Command-side replica: order-service keeps a read-only copy of product name and price, updated from catalog events. Checkout never calls catalog at request time.
- API composition: the gateway composes the cart view and the order detail view by calling several services. Each call is a local query. Do not add CQRS read models in the first pass.
- Service discovery: use Kubernetes DNS and Services. No extra registry.
- Microservice chassis: libs/rust-common and libs/go-common are the chassis. They hold config, logging, tracing, health, auth and the outbox. Services never copy this code.
- Externalized configuration: the same image runs in every environment. Only environment variables change.
- Access token pattern: the gateway validates the JWT and forwards the user id and roles in signed headers or the original token.
- Multi-service flows must stay shallow. If one operation needs more than two network hops, rethink the service boundary.

==================================================
3. SERVICES
==================================================

Rust services (Axum, Tokio, SQLx):
- identity-service: signup, signin, refresh tokens, logout, roles (customer, admin). Argon2id password hashing. Issues JWT access tokens (15 minutes) and rotating refresh tokens.
- cart-service: carts stored in Redis with a TTL. Add, update, remove, clear, merge guest cart into user cart.
- inventory-service: stock levels in Postgres. Reserve, release and commit stock. Use row level locking or optimistic version checks so stock never goes below zero.
- payment-service: payment intents, idempotency keys, a mock payment provider behind a trait, refunds. Emits payment events.

Go services (chi, pgx, go-redis):
- api-gateway: routing, JWT validation, rate limiting in Redis, request IDs, CORS, timeouts, circuit breaker on upstream calls.
- catalog-service: products, categories, search by name and filters, cursor pagination. Read-through Redis cache with explicit invalidation on update.
- order-service: order lifecycle and the saga orchestrator. Order states: PENDING, STOCK_RESERVED, PAID, CONFIRMED, CANCELLED, FAILED.
- notification-service: consumes events and sends email or SMS through a stub provider. Retries with backoff and a dead letter topic.

Saga for checkout:
1. order-service creates the order in PENDING and writes OrderCreated to the outbox.
2. inventory-service reserves stock and emits StockReserved or StockReservationFailed.
3. payment-service charges and emits PaymentSucceeded or PaymentFailed.
4. order-service moves the order to CONFIRMED or runs compensation (release stock, refund, CANCELLED).
5. notification-service reacts to the final events.

Optional later, not in the first pass:
- shipping-service (Go) consumes OrderConfirmed and tracks delivery.

==================================================
4. TECH STACK AND VERSIONS
==================================================

Pin every version. Use current stable releases. State the versions you chose in the README.

Rust:
- axum, tokio, tower, tower-http
- sqlx with compile-time checked queries and offline mode
- redis with deadpool-redis
- rdkafka (or lapin if RabbitMQ is chosen)
- serde, validator, thiserror, anyhow (only in main), uuid, time
- argon2, jsonwebtoken
- tracing, tracing-subscriber (JSON), opentelemetry, metrics-exporter-prometheus
- utoipa for OpenAPI
- Shared crate in libs/rust-common, used by path. Each service has its own Cargo.toml, Cargo.lock and deny.toml.
- sea-orm-migration for the migrator (raw SQL inside each migration file). Queries stay in sqlx.

Go:
- Go 1.23 or newer, chi, pgx v5, go-redis v9
- franz-go (or amqp091-go if RabbitMQ is chosen)
- log/slog with JSON output
- golang-migrate for migrations (SQL files)
- otel SDK and the Prometheus client
- go.work file with a shared module named common

Infra:
- PostgreSQL 16, one database per service, one Postgres container locally with separate databases and separate users
- Redis 7
- Message broker: Kafka in KRaft mode (no ZooKeeper). Put the broker behind a small interface or trait named EventBus so RabbitMQ can replace it. Provide both a Kafka and a RabbitMQ compose profile if the effort is small, otherwise Kafka only.
- Docker and Docker Compose for local
- Kubernetes manifests with Kustomize (base and overlays for dev and prod)
- Local observability: Prometheus, Grafana, Jaeger or Tempo, Loki optional

==================================================
5. REPO LAYOUT
==================================================

Use one monorepo for the bootstrap. Keep each service self contained so it can move to its own repo later.

ecommerce-platform/
  Makefile
  README.md
  compose.yaml
  compose.observability.yaml
  .env.example
  .github/workflows/ci.yml
  contracts/
    events/             JSON Schema or Protobuf for every event
    openapi/            one OpenAPI file per service
  libs/
    rust-common/        config, errors, tracing, health, auth extractors, outbox, EventBus trait
    go-common/          same concerns in Go
  services/
    identity-service/   (Rust)
    cart-service/       (Rust)
    inventory-service/  (Rust)
    payment-service/    (Rust)
    api-gateway/        (Go)
    catalog-service/    (Go)
    order-service/      (Go)
    notification-service/ (Go)
  deploy/
    k8s/base/
    k8s/overlays/dev/
    k8s/overlays/prod/
    postgres/init/      create databases and users
  scripts/

RUST SERVICE FORMAT (mandatory for identity, cart, inventory and payment)

Every Rust service is a standalone Cargo project. It follows the exact layout below. This is my existing project format. Do not invent a different one.

<service>/
├── API-CONTRACT.md
├── api-guide.md
├── Cargo.toml
├── Cargo.lock
├── compose.yaml                 runs this service alone with its own Postgres and Redis
├── crates/
│   └── <service>-domain/        pure domain types and rules, no framework code
│       ├── Cargo.toml
│       └── src/lib.rs
├── deny.toml
├── Dockerfile
├── docs/
│   ├── README.md
│   ├── api.md
│   ├── architecture.md
│   └── best-practices-audit.md
├── Makefile
├── README.md
├── sqlx.toml
└── src/
    ├── main.rs                  starts the process, calls bootstrap
    ├── bootstrap.rs             builds AppState, pools, clients, router, background tasks
    ├── config.rs                typed config from environment variables
    ├── openapi.rs               utoipa OpenAPI document
    ├── controller/mod.rs        re-exports every controller
    ├── model/mod.rs             re-exports every model
    ├── repository/mod.rs        re-exports every repository
    ├── routes/mod.rs            merges every feature router
    ├── service/mod.rs           re-exports every service
    ├── health/                  controller.rs, mod.rs, routes.rs
    ├── http/
    │   ├── mod.rs
    │   ├── auth.rs              extractors for the current user and roles
    │   ├── response.rs          the one JSON success and error shape
    │   └── validated_json.rs    extractor that parses and validates the body
    ├── events/                  publisher.rs, consumer.rs, mod.rs
    ├── outbox/                  model.rs, repository.rs, relay.rs, mod.rs
    ├── migration/
    │   ├── mod.rs               lists every migration in order
    │   └── mYYYYMMDD_NNNNNN_name.rs
    ├── tests/
    │   ├── database.rs          test database helper
    │   └── mod.rs
    ├── utils/mod.rs
    └── <feature>/               one folder per feature, see below

Feature module format (copy it for every resource):

<feature>/
├── mod.rs
├── controller.rs                HTTP handlers only, thin
├── model.rs                     entities, request and response types, validation
├── repository.rs                SQL only, behind a trait
├── routes.rs                    builds the feature Router
└── service.rs                   business logic, no HTTP types

When a feature has several entities, split model, repository and service into folders with one file per entity. Keep controller.rs and routes.rs as single files. Example:

auth/
├── controller.rs
├── mod.rs
├── routes.rs
├── model/       mod.rs, session.rs, password_reset.rs, login_log.rs
├── repository/  mod.rs, session.rs, password_reset.rs, login_log.rs
└── service/     mod.rs, auth.rs, rbac.rs, redis.rs

Feature modules per Rust service:
- identity-service: auth (credentials, session, password_reset, login_log, rbac, redis), user, health, http, utils with mail.rs
- cart-service: cart, health, http
- inventory-service: inventory (stock, reservation), health, http, events, outbox
- payment-service: payment (service folder with payment.rs and a provider trait plus mock_provider.rs, refund), health, http, events, outbox

Layer rules:
- controller calls service. It never calls repository.
- service calls repository and the EventBus. It never sees HTTP types.
- repository holds all SQL. It returns model types.
- A controller parses input with validated_json, calls one service method, and returns through http/response.rs.
- Routes are merged only in routes/mod.rs.
- Every new feature gets its own migration file and its own line in migration/mod.rs.

GO SERVICE FORMAT (api-gateway, catalog, order, notification)

Go services mirror the Rust format with Go naming and folders:

<service>/
├── API-CONTRACT.md
├── api-guide.md
├── go.mod
├── go.sum
├── compose.yaml
├── Dockerfile
├── Makefile
├── README.md
├── docs/                        README.md, api.md, architecture.md, best-practices-audit.md
├── migrations/                  numbered SQL files for golang-migrate
├── cmd/
│   └── server/main.go           starts the process, calls bootstrap
└── internal/
    ├── bootstrap/bootstrap.go
    ├── config/config.go
    ├── openapi/                 generated spec embedded in the binary
    ├── health/                  controller.go, routes.go
    ├── httpx/                   auth.go, response.go, validated_json.go
    ├── events/                  publisher.go, consumer.go
    ├── outbox/                  model.go, repository.go, relay.go
    ├── tests/                   database.go
    └── <feature>/               controller.go, model.go, repository.go, routes.go, service.go

The same layer rules apply. Feature modules per Go service:
- api-gateway: proxy, ratelimit, auth, health
- catalog-service: product, category, search, health
- order-service: order, saga, replica (product price copy), health
- notification-service: notification, provider, health

DOCUMENTATION FILES (every service)
- API-CONTRACT.md: every endpoint with request, response, status codes and error codes. Kept in sync with the OpenAPI file.
- api-guide.md: how a client calls the service, auth flow and examples with curl.
- docs/architecture.md: modules, data model, events in and out, saga steps the service takes part in.
- docs/best-practices-audit.md: a checklist of the rules in this prompt with pass or fail for this service.
- docs/api.md and docs/README.md: endpoint reference and an index of the docs.

==================================================
6. CROSS-CUTTING REQUIREMENTS
==================================================

Every service must have:

Configuration
- 12 factor. All config from environment variables, parsed and validated at startup. Fail fast on missing values.
- No secrets in the repo. Use .env.example locally and Kubernetes Secrets in the cluster.

HTTP
- Versioned routes: /api/v1/...
- Consistent JSON error shape: code, message, request_id, details.
- Request ID on every request, propagated to downstream calls and logs.
- Timeouts on every inbound and outbound call.
- Request body size limits.
- Input validation on every endpoint.
- Cursor pagination for lists. Default limit 20, max 100.
- Idempotency-Key header on POST endpoints that create money or orders.

Health
- GET /healthz (liveness, no dependencies)
- GET /readyz (readiness, checks Postgres, Redis and broker)
- GET /metrics (Prometheus)

Shutdown
- Handle SIGTERM. Stop accepting requests, finish in-flight work, flush the outbox, close pools, then exit.

Observability
- Structured JSON logs with trace_id and request_id.
- Never log passwords, tokens, card data or full emails.
- Metrics: request count, latency histogram, error count, DB pool usage, consumer lag, outbox backlog.
- Distributed tracing across HTTP and broker messages (propagate trace context in message headers).
- Audit log: identity, payment and order services write an audit record for every sign in, password change, payment attempt and order state change.
- Exception tracking: unexpected errors carry the request id and trace id so one search finds the full story.
- Log every deployment with the image tag and git commit.

Security
- JWT validated at the gateway and again in each service that needs the user. Services trust claims only after signature check.
- Passwords hashed with Argon2id.
- Refresh tokens are stored hashed and rotated on use.
- Parameterized queries only.
- Containers run as non-root with a read-only root filesystem.
- Rate limit signin and signup by IP and by account.

Resilience
- Retries with exponential backoff and jitter, only for idempotent calls.
- Circuit breaker on service to service HTTP calls.
- Bulkheads: bounded connection pools and bounded worker pools.
- Dead letter topic for messages that fail after the retry limit.
- Graceful degradation: if Redis is down, catalog reads fall back to Postgres and the gateway rate limiter fails open with an alert metric.

==================================================
7. POSTGRESQL RULES
==================================================

- One database and one user per service. A user can only touch its own database.
- Rust services: migrations are Rust files in src/migration named mYYYYMMDD_NNNNNN_name.rs and listed in src/migration/mod.rs. Go services: numbered SQL files in migrations/. Forward only. Run by a migrate command in a separate job or init container before the service starts.
- UUID v7 primary keys (or bigint identity). Pick one and use it everywhere.
- created_at and updated_at on every table, stored as timestamptz in UTC.
- Money is stored as integer minor units plus a currency code. Never float.
- Foreign keys inside a service only. Never across services.
- Indexes for every query pattern. Add a short comment in the migration saying which query the index serves.
- Outbox table in every service that publishes events: id, aggregate_id, event_type, payload, headers, created_at, published_at.
- A background relay reads unpublished outbox rows with FOR UPDATE SKIP LOCKED, publishes them, then marks them.
- Inbox or processed_messages table in every consuming service for idempotency (message_id primary key).
- Connection pool sizes come from config and stay small.
- Soft delete only where the business needs history.

==================================================
8. MESSAGING RULES
==================================================

Event envelope (JSON):
- event_id (uuid)
- event_type (for example order.created.v1)
- occurred_at (RFC 3339 UTC)
- producer (service name)
- correlation_id (the saga or request id)
- trace_context
- data (the payload)

Rules:
- Topic naming: domain.entity.event, for example orders.order.created.
- Partition key is the aggregate id, so events for one order stay ordered.
- Events are facts in the past tense. Commands are not events.
- Version every event. Only add optional fields in a minor change.
- Producers: acks=all, idempotent producer enabled.
- Consumers: manual offset commit after the handler and the inbox write succeed.
- Retry topic with delay, then dead letter topic.
- Store every event schema in contracts/events and validate in tests.
- Provide a script that creates all topics with partition and retention settings.

==================================================
9. REDIS RULES
==================================================

- Key format: service:entity:id, for example cart:user:123.
- Every key has a TTL. No exceptions.
- Cart data: Redis hash per cart, TTL 7 days, refreshed on write.
- Catalog cache: cache aside with a short TTL and explicit delete on update. Add a small random offset to TTLs to avoid mass expiry.
- Protect hot keys from stampede with a single flight lock.
- Rate limiter: sliding window or token bucket using a Lua script.
- Never use Redis as the source of truth for orders, payments or stock.
- Never run KEYS in application code. Use SCAN if you must.
- Set connection pool limits and command timeouts.

==================================================
10. DOCKER RULES
==================================================

- Multi-stage builds.
- Rust: build with cargo-chef for dependency caching, final image is distroless or debian-slim.
- Go: static binary with CGO disabled, final image is distroless or scratch with CA certificates.
- Non-root user, no shell in the final image where possible.
- .dockerignore in every service.
- HEALTHCHECK or compose healthchecks for Postgres, Redis and the broker. Services wait with depends_on and condition service_healthy.
- Pin base image versions. No latest tags.
- compose.yaml at the root starts the full stack. Each service also has its own compose.yaml to run alone. Named volumes for data. A single network.

==================================================
11. KUBERNETES RULES
==================================================

For every service provide:
- Deployment with resource requests and limits
- Readiness, liveness and startup probes
- Horizontal Pod Autoscaler
- PodDisruptionBudget
- Service (ClusterIP)
- ConfigMap and Secret references
- ServiceAccount with least privilege
- securityContext: runAsNonRoot, readOnlyRootFilesystem, drop all capabilities
- topologySpreadConstraints and a rolling update strategy with maxUnavailable 0
- Migration Job that runs before the rollout

Cluster level:
- Ingress that routes only to api-gateway
- NetworkPolicy: default deny, then allow only the calls each service needs
- Postgres, Redis and Kafka are provided as local dev manifests only. In prod they come from managed services or operators. Say so in the README.
- Kustomize overlays for dev and prod. Image tags are set by overlay, never by hand edits.

==================================================
12. MAKEFILE TARGETS
==================================================

Root Makefile (use .PHONY, a help target that lists all targets, and shell safe settings):
- make help
- make setup (check tools, copy .env.example to .env)
- make up (docker compose up with build)
- make down
- make logs s=<service>
- make ps
- make build (all services)
- make build-svc s=<service>
- make test (unit tests for all services)
- make test-e2e (spin up the stack and run cross-service tests)
- make lint (cargo clippy with warnings denied, cargo fmt check, golangci-lint)
- make fmt
- make migrate-up s=<service>
- make migrate-down s=<service>
- make migrate-new s=<service> name=<name>
- make topics (create broker topics)
- make seed (sample products, users, stock)
- make psql s=<service>
- make redis-cli
- make k8s-dev-up (kind or minikube cluster plus kustomize apply)
- make k8s-dev-down
- make images (build and tag all images)
- make clean

Each service Makefile has: run, test, lint, build, migrate-up, migrate-down.

==================================================
13. TESTING AND CI
==================================================

- Unit tests for business logic with fakes for repositories.
- Repository tests against a real Postgres using testcontainers.
- Consumer and producer tests against a real broker container.
- Contract tests that validate every event against its schema.
- Service component tests: run one service alone with a real Postgres and Redis and stubs for its neighbors.
- HTTP contract tests: each caller checks the OpenAPI file of the service it calls.
- One end to end test for the happy checkout path and one for payment failure with compensation.
- GitHub Actions workflow: lint, test, build images, scan images with Trivy, run the end to end test on main.
- Rust: cargo audit and cargo deny. Go: govulncheck.

==================================================
14. DOS AND DON'TS
==================================================

DO
- Keep services small and focused on one business capability.
- Use the outbox and inbox patterns.
- Make every handler and consumer idempotent.
- Set timeouts, limits and pool sizes explicitly.
- Version APIs and events.
- Use typed errors. Map them to HTTP codes in one place.
- Write the README for each service before you write its code.
- Use compile-time checked SQL in Rust.
- Pass context.Context in Go on every call that does IO.
- Keep business logic free of framework types so it can be unit tested.

DON'T
- Don't share a database or tables between services.
- Don't call services in a chain deeper than two hops.
- Don't use distributed transactions or two phase commit.
- Don't use unwrap, expect or panic in Rust request paths.
- Don't ignore errors in Go. Wrap them with context.
- Don't use floats for money.
- Don't store secrets in images, manifests or git.
- Don't use latest image tags.
- Don't build a shared "models" library that couples services. Share only contracts and infrastructure helpers.
- Don't add services, features or abstractions beyond what this prompt lists.
- Don't leave TODO placeholders. If something is out of scope, say so in the README.

==================================================
15. OUTPUT INSTRUCTIONS AND PHASES
==================================================

Output rules:
- Print the full file tree first, then each file with its path as a title line.
- Give complete files. No snippets, no "rest unchanged" comments.
- Code must compile and run as written. Check imports, types and versions.
- Keep each reply focused on one phase.
- At the end of each phase, list the exact commands I run to verify it and the expected result.
- If a choice is open, pick the default stated here and tell me in one line.

Phases I:
1. Repo skeleton, root Makefile, .env.example, README, Postgres init scripts, compose.yaml for Postgres, Redis and Kafka.
2. Shared libraries: rust-common and go-common (config, errors, logging, tracing, health, auth middleware, EventBus, outbox relay, inbox helper).
3. Event contracts and the topic creation script.
4. identity-service (Rust), built exactly in the Rust service format from section 5. This is the pattern service. Every later Rust service copies its structure. Go services copy the Go format.
5. api-gateway (Go).
6. catalog-service (Go).
7. cart-service (Rust).
8. inventory-service (Rust).
9. order-service (Go) with the saga orchestrator.
10. payment-service (Rust).
11. notification-service (Go).
12. Dockerfiles and full compose wiring for all services.
13. Observability stack and dashboards.
14. Kubernetes manifests with Kustomize overlays.
15. Tests and the GitHub Actions workflow.

Definition of done for each service:
- make up starts it and /readyz returns 200.
- Unit and repository tests pass.
- Its events appear on the broker with the correct envelope.
- Its README lists env vars, endpoints, events in and out.
- Lint passes with zero warnings.

Start with phase 1 now.
