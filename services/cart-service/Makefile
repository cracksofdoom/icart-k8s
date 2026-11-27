SHELL := /bin/sh
.SHELLFLAGS := -eu -c
.PHONY: run test lint build migrate-up migrate-down
run:
	@docker compose --env-file ../../.env up --build -d --wait
test:
	@cargo test --workspace
lint:
	@cargo fmt --all --check
	@cargo clippy --workspace --all-targets -- -D warnings
build:
	@cargo build --release
migrate-up migrate-down:
	@echo 'Cart uses Redis and has no migrations.'

