SHELL := /bin/sh
.SHELLFLAGS := -eu -c
.PHONY: run test lint deny build migrate-up migrate-down
run:
	@cargo run
test:
	@cargo test --workspace --locked
lint:
	@cargo fmt --all --check
	@cargo clippy --workspace --all-targets -- -D warnings
deny:
	@cargo deny check
build:
	@cargo build --release --locked
migrate-up:
	@cargo run -- --migrate
migrate-down:
	@echo 'Migrations are forward-only.' >&2
	@exit 2
