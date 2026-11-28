FROM rust:1.99.1-bookworm AS builder
RUN apt-get update && apt-get install --no-install-recommends -y cmake && rm -rf /var/lib/apt/lists/*
WORKDIR /app/services/order-service
COPY services/order-service/Cargo.toml services/order-service/Cargo.lock ./
COPY services/order-service/crates ./crates
COPY services/order-service/src ./src
COPY services/order-service/migrations ./migrations
RUN cargo build --release --locked

FROM debian:12.15-slim
RUN apt-get update && apt-get install --no-install-recommends -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/services/order-service/target/release/order-service /app/order-service
COPY --from=builder /app/services/order-service/migrations /app/migrations
WORKDIR /app
USER 65532:65532
EXPOSE 3005
ENTRYPOINT ["/app/order-service"]
