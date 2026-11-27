FROM rust:1.99.1-bookworm AS chef
RUN cargo install cargo-chef --version 0.1.78 --locked
WORKDIR /app

FROM chef AS planner
COPY libs/rust-common libs/rust-common
COPY services/cart-service services/cart-service
WORKDIR /app/services/cart-service
RUN cargo chef prepare --recipe-path recipe.json

FROM chef AS builder
COPY --from=planner /app/services/cart-service/recipe.json /app/services/cart-service/recipe.json
COPY libs/rust-common /app/libs/rust-common
WORKDIR /app/services/cart-service
RUN cargo chef cook --release --recipe-path recipe.json
COPY services/cart-service /app/services/cart-service
RUN cargo build --release --locked

FROM debian:12.15-slim
RUN apt-get update && apt-get install --no-install-recommends -y ca-certificates curl && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/services/cart-service/target/release/cart-service /usr/local/bin/cart-service
USER 65532:65532
EXPOSE 3002
ENTRYPOINT ["/usr/local/bin/cart-service"]

