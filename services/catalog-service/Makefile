SHELL := /bin/sh
.SHELLFLAGS := -eu -c
.PHONY: run test lint build migrate-up migrate-down
run:
	@cargo run
test:
	@cargo test --locked --workspace
lint:
	@cargo fmt --all --check
	@cargo clippy --workspace --all-targets -- -D warnings
build:
	@cargo build --release --locked
migrate-up:
	@cargo run -- --migrate
migrate-down:
	@echo 'Migrations are forward-only.' >&2
	@exit 2
