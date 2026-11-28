FROM rust:1.99.1-bookworm AS builder
RUN apt-get update && apt-get install --no-install-recommends -y cmake && rm -rf /var/lib/apt/lists/*
WORKDIR /app/services/outbox-relay
COPY services/outbox-relay/Cargo.toml services/outbox-relay/Cargo.lock ./
COPY services/outbox-relay/src ./src
RUN cargo build --release --locked

FROM debian:12.15-slim
RUN apt-get update && apt-get install --no-install-recommends -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/services/outbox-relay/target/release/outbox-relay /app/outbox-relay
USER 65532:65532
ENTRYPOINT ["/app/outbox-relay"]
