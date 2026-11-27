FROM rust:1.99.1-bookworm AS chef
RUN cargo install cargo-chef --version 0.1.78 --locked
WORKDIR /app

FROM chef AS planner
COPY libs/rust-common libs/rust-common
COPY services/inventory-service services/inventory-service
WORKDIR /app/services/inventory-service
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/services/inventory-service/recipe.json /app/services/inventory-service/recipe.json
COPY libs/rust-common /app/libs/rust-common
WORKDIR /app/services/inventory-service
RUN cargo chef cook --release --recipe-path recipe.json
COPY services/inventory-service /app/services/inventory-service
RUN cargo build --release --locked

FROM debian:12.15-slim
RUN apt-get update && apt-get install --no-install-recommends -y ca-certificates curl && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/services/inventory-service/target/release/inventory-service /usr/local/bin/inventory-service
USER 65532:65532
EXPOSE 3003
ENTRYPOINT ["/usr/local/bin/inventory-service"]

