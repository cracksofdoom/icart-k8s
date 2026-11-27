SHELL := /bin/sh
.SHELLFLAGS := -eu -c
.PHONY: run test lint build migrate-up migrate-down

run:
	@go run ./cmd/server
test:
	@go test ./...
lint:
	@go vet ./...
build:
	@go build ./cmd/server
migrate-up:
	@go run ./cmd/server --migrate
migrate-down:
	@echo 'Migrations are forward-only.' >&2
	@exit 2

