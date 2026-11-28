FROM rust:1.99.1-bookworm AS builder
RUN apt-get update && apt-get install --no-install-recommends -y cmake && rm -rf /var/lib/apt/lists/*
WORKDIR /app/services/notification-service
COPY services/notification-service/Cargo.toml services/notification-service/Cargo.lock ./
COPY services/notification-service/crates ./crates
COPY services/notification-service/src ./src
COPY services/notification-service/migrations ./migrations
RUN cargo build --release --locked

FROM debian:12.15-slim
RUN apt-get update && apt-get install --no-install-recommends -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/services/notification-service/target/release/notification-service /app/notification-service
COPY --from=builder /app/services/notification-service/migrations /app/migrations
WORKDIR /app
USER 65532:65532
EXPOSE 3007
ENTRYPOINT ["/app/notification-service"]
