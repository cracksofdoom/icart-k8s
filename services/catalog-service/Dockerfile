FROM rust:1.99.1-bookworm AS builder
RUN apt-get update && apt-get install --no-install-recommends -y cmake && rm -rf /var/lib/apt/lists/*
WORKDIR /app
COPY libs/rust-common /app/libs/rust-common
COPY services/catalog-service /app/services/catalog-service
WORKDIR /app/services/catalog-service
RUN cargo build --release --locked

FROM debian:12.15-slim
RUN apt-get update && apt-get install --no-install-recommends -y ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/services/catalog-service/target/release/catalog-service /app/catalog-service
COPY --from=builder /app/services/catalog-service/migrations /app/migrations
WORKDIR /app
USER 65532:65532
EXPOSE 3004
ENTRYPOINT ["/app/catalog-service"]
