FROM golang:1.26.0-bookworm AS builder
WORKDIR /app
COPY libs/go-common/go.mod libs/go-common/go.mod
COPY services/catalog-service/go.mod services/catalog-service/go.mod
COPY services/catalog-service/go.sum services/catalog-service/go.sum
WORKDIR /app/services/catalog-service
RUN set -eu; for attempt in 1 2 3; do GOWORK=off go mod download && break; if [ "$attempt" -eq 3 ]; then exit 1; fi; sleep 5; done
COPY libs/go-common /app/libs/go-common
COPY services/catalog-service /app/services/catalog-service
RUN CGO_ENABLED=0 GOOS=linux GOWORK=off go build -mod=mod -trimpath -ldflags='-s -w' -o /out/catalog-service ./cmd/server

FROM scratch
COPY --from=builder /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/
COPY --from=builder /out/catalog-service /app/catalog-service
COPY --from=builder /app/services/catalog-service/migrations /app/migrations
WORKDIR /app
USER 65532:65532
EXPOSE 3004
ENTRYPOINT ["/app/catalog-service"]

