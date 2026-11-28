FROM rust:1.99.1-bookworm AS builder
WORKDIR /app/services/api-gateway
COPY services/api-gateway/Cargo.toml services/api-gateway/Cargo.lock ./
COPY services/api-gateway/crates ./crates
COPY services/api-gateway/src ./src
RUN cargo build --release --locked

FROM debian:12.15-slim
RUN apt-get update && apt-get install --no-install-recommends -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/services/api-gateway/target/release/api-gateway /api-gateway
USER 65532:65532
EXPOSE 3000
ENTRYPOINT ["/api-gateway"]
