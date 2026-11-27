FROM rust:1.99.1-bookworm AS chef
RUN cargo install cargo-chef --version 0.1.78 --locked
WORKDIR /app

FROM chef AS planner
COPY libs/rust-common libs/rust-common
COPY services/identity-service services/identity-service
WORKDIR /app/services/identity-service
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/services/identity-service/recipe.json /app/services/identity-service/recipe.json
COPY libs/rust-common /app/libs/rust-common
WORKDIR /app/services/identity-service
RUN cargo chef cook --release --recipe-path recipe.json
COPY services/identity-service /app/services/identity-service
RUN cargo build --release --locked

FROM debian:12.15-slim
RUN apt-get update && apt-get install --no-install-recommends -y ca-certificates curl && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/services/identity-service/target/release/identity-service /usr/local/bin/identity-service
USER 65532:65532
EXPOSE 3001
ENTRYPOINT ["/usr/local/bin/identity-service"]

