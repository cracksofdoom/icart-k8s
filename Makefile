SHELL := /bin/sh
.SHELLFLAGS := -eu -c
.DEFAULT_GOAL := help

K8S_CONTEXT ?= kind-icart
K8S_NAMESPACE ?= icart
K8S_ENV ?= dev
K8S_SERVICE ?= $(s)
K8S_REPLICAS ?= 2
K8S_TAIL ?= 100
K8S_TIMEOUT ?= 180s
K8S_OVERLAY = deploy/k8s/overlays/$(K8S_ENV)

.PHONY: help setup up down logs ps build build-svc test test-e2e lint fmt migrate-up migrate-down migrate-new topics seed psql redis-cli images clean \
 k8s-check k8s-context k8s-cluster-info k8s-dev-up k8s-dev-down k8s-validate k8s-diff k8s-apply k8s-delete k8s-status k8s-pods k8s-services k8s-events k8s-logs k8s-describe k8s-rollout k8s-restart k8s-scale k8s-port-forward k8s-hpa k8s-pdb k8s-jobs k8s-secret-check k8s-secret-apply k8s-load-images

help:
	@echo 'Local: setup up down logs s=<name> ps psql s=<name> redis-cli clean'
	@echo 'Build: build build-svc s=<name> test lint fmt images'
	@echo 'Kubernetes (set K8S_CONTEXT and K8S_NAMESPACE as needed):'
	@echo '  k8s-dev-up / k8s-dev-down  Create or remove the local kind cluster'
	@echo '  k8s-context / k8s-cluster-info / k8s-validate / k8s-diff / k8s-apply'
	@echo '  k8s-status / k8s-pods / k8s-services / k8s-events / k8s-hpa / k8s-pdb / k8s-jobs'
	@echo '  k8s-logs / k8s-describe / k8s-rollout / k8s-restart / k8s-scale / k8s-port-forward'
	@echo '  k8s-secret-check / k8s-delete'
	@echo '  Service commands use K8S_SERVICE=<name>; k8s-scale uses K8S_REPLICAS=<n>.'

setup:
	@command -v docker >/dev/null || { echo 'Docker is required' >&2; exit 1; }
	@docker compose version >/dev/null || { echo 'Docker Compose is required' >&2; exit 1; }
	@command -v python3 >/dev/null || { echo 'Python 3 is required' >&2; exit 1; }
	@python3 scripts/setup-env.py

up: setup
	@docker compose up --build -d --wait

down:
	@docker compose down

logs:
	@docker compose logs -f $(s)

ps:
	@docker compose ps

psql:
	@case '$(s)' in identity|inventory|payment|catalog|order|notification) ;; *) echo 'Use s=identity|inventory|payment|catalog|order|notification' >&2; exit 2;; esac
	@docker compose exec postgres psql -U postgres -d '$(s)_db'

redis-cli:
	@docker compose exec redis redis-cli

clean:
	@docker compose down --volumes --remove-orphans

build:
	@for dir in services/*; do if test -f "$$dir/Cargo.toml"; then (cd "$$dir" && cargo build --locked); elif test -f "$$dir/go.mod"; then (cd "$$dir" && go build ./...); fi; done

build-svc:
	@case '$(s)' in identity-service|cart-service|inventory-service|payment-service|api-gateway|catalog-service|order-service|notification-service) ;; *) echo 'Set s to a platform service name' >&2; exit 2;; esac
	@if test -f 'services/$(s)/Cargo.toml'; then cd 'services/$(s)' && cargo build --locked; elif test -f 'services/$(s)/go.mod'; then cd 'services/$(s)' && go build ./...; else echo 'Service $(s) has no implementation yet' >&2; exit 2; fi

test:
	@for dir in services/*; do if test -f "$$dir/Cargo.toml"; then (cd "$$dir" && cargo test --locked --workspace); elif test -f "$$dir/go.mod"; then (cd "$$dir" && go test ./...); fi; done

lint:
	@for dir in services/*; do if test -f "$$dir/Cargo.toml"; then (cd "$$dir" && cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings); elif test -f "$$dir/go.mod"; then (cd "$$dir" && go vet ./...); fi; done

fmt:
	@for dir in services/*; do if test -f "$$dir/Cargo.toml"; then (cd "$$dir" && cargo fmt --all); elif test -f "$$dir/go.mod"; then find "$$dir" -name '*.go' -type f -exec gofmt -w {} +; fi; done

migrate-up:
	@case '$(s)' in identity-service) ;; *) echo 'Migrations are not implemented for $(s)' >&2; exit 2;; esac
	@set -a; . ./.env; set +a; cd services/identity-service; DATABASE_URL="postgres://identity_app:$${IDENTITY_DB_PASSWORD}@127.0.0.1:$${POSTGRES_PORT}/identity_db" cargo run --locked -- --migrate

migrate-down:
	@echo 'Migrations are forward-only. For disposable local data use make clean.' >&2
	@exit 2

test-e2e migrate-new topics seed images:
	@echo 'This target requires a later bootstrap phase.' >&2
	@exit 2

k8s-check:
	@command -v kubectl >/dev/null || { echo 'kubectl is required' >&2; exit 1; }
	@kubectl config get-contexts -o name | grep -Fx '$(K8S_CONTEXT)' >/dev/null || { echo 'Kubernetes context $(K8S_CONTEXT) does not exist' >&2; exit 1; }

k8s-context: k8s-check
	@echo 'Context: $(K8S_CONTEXT)'
	@echo 'Namespace: $(K8S_NAMESPACE)'
	@echo 'Overlay: $(K8S_OVERLAY)'

k8s-cluster-info: k8s-check
	@kubectl --context '$(K8S_CONTEXT)' cluster-info

k8s-dev-up:
	@command -v kind >/dev/null || { echo 'kind is required to create a local cluster' >&2; exit 1; }
	@kind get clusters | grep -Fx icart >/dev/null || kind create cluster --name icart
	@kubectl --context kind-icart create namespace '$(K8S_NAMESPACE)' --dry-run=client -o yaml | kubectl --context kind-icart apply -f -

k8s-dev-down:
	@command -v kind >/dev/null || { echo 'kind is required' >&2; exit 1; }
	@kind delete cluster --name icart

k8s-validate:
	@test -f '$(K8S_OVERLAY)/kustomization.yaml' || { echo 'Overlay $(K8S_OVERLAY) does not exist yet' >&2; exit 2; }
	@kubectl kustomize '$(K8S_OVERLAY)' >/dev/null

k8s-diff: k8s-check k8s-validate
	@kubectl --context '$(K8S_CONTEXT)' --namespace '$(K8S_NAMESPACE)' diff -k '$(K8S_OVERLAY)' || status=$$?; test "$${status:-0}" -le 1

k8s-apply: k8s-check k8s-validate
	@kubectl --context '$(K8S_CONTEXT)' --namespace '$(K8S_NAMESPACE)' apply -k '$(K8S_OVERLAY)'

k8s-delete: k8s-check k8s-validate
	@kubectl --context '$(K8S_CONTEXT)' --namespace '$(K8S_NAMESPACE)' delete -k '$(K8S_OVERLAY)'

k8s-status: k8s-check
	@kubectl --context '$(K8S_CONTEXT)' --namespace '$(K8S_NAMESPACE)' get deployments,pods,services

k8s-pods k8s-services k8s-events k8s-hpa k8s-pdb k8s-jobs: k8s-check
	@case '$@' in k8s-pods) resource=pods;; k8s-services) resource=services;; k8s-events) resource=events;; k8s-hpa) resource=hpa;; k8s-pdb) resource=pdb;; k8s-jobs) resource=jobs;; esac; kubectl --context '$(K8S_CONTEXT)' --namespace '$(K8S_NAMESPACE)' get "$$resource" -o wide

k8s-logs k8s-describe k8s-rollout k8s-restart k8s-scale k8s-port-forward: k8s-check
	@case '$(K8S_SERVICE)' in identity-service|cart-service|inventory-service|payment-service|api-gateway|catalog-service|order-service|notification-service) ;; *) echo 'Set K8S_SERVICE to a platform service name' >&2; exit 2;; esac
	@case '$@' in \
	  k8s-logs) kubectl --context '$(K8S_CONTEXT)' -n '$(K8S_NAMESPACE)' logs deployment/'$(K8S_SERVICE)' --all-containers=true --tail='$(K8S_TAIL)' -f;; \
	  k8s-describe) kubectl --context '$(K8S_CONTEXT)' -n '$(K8S_NAMESPACE)' describe deployment/'$(K8S_SERVICE)';; \
	  k8s-rollout) kubectl --context '$(K8S_CONTEXT)' -n '$(K8S_NAMESPACE)' rollout status deployment/'$(K8S_SERVICE)' --timeout='$(K8S_TIMEOUT)';; \
	  k8s-restart) kubectl --context '$(K8S_CONTEXT)' -n '$(K8S_NAMESPACE)' rollout restart deployment/'$(K8S_SERVICE)';; \
	  k8s-scale) kubectl --context '$(K8S_CONTEXT)' -n '$(K8S_NAMESPACE)' scale deployment/'$(K8S_SERVICE)' --replicas='$(K8S_REPLICAS)';; \
	  k8s-port-forward) : "$${LOCAL_PORT:?set LOCAL_PORT}" "$${REMOTE_PORT:?set REMOTE_PORT}"; kubectl --context '$(K8S_CONTEXT)' -n '$(K8S_NAMESPACE)' port-forward service/'$(K8S_SERVICE)' "$$LOCAL_PORT:$$REMOTE_PORT";; \
	  esac

k8s-secret-check: k8s-check
	@kubectl --context '$(K8S_CONTEXT)' -n '$(K8S_NAMESPACE)' get secret icart-service-secrets -o name
k8s-secret-apply: k8s-check
	@sh deploy/k8s/scripts/create-secrets.sh

k8s-load-images:
	@for img in identity cart inventory catalog payment; do kind load docker-image icart/$$img-service:0.1.0 --name icart; done
	@kind load docker-image icart/api-gateway:0.1.0 --name icart
