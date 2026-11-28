SHELL := /bin/sh
.SHELLFLAGS := -eu -c
.PHONY: run test lint build
run:
	@cargo run --locked
test:
	@cargo test --locked
lint:
	@cargo fmt --check
	@cargo clippy --all-targets -- -D warnings
build:
	@cargo build --release --locked
