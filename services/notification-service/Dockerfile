FROM golang:1.26.0-bookworm AS builder
WORKDIR /app
COPY services/notification-service/go.mod services/notification-service/go.sum ./
RUN set -eu; for attempt in 1 2 3; do GOWORK=off go mod download && break; if [ "$attempt" -eq 3 ]; then exit 1; fi; sleep 5; done
COPY services/notification-service .
RUN CGO_ENABLED=0 GOOS=linux GOWORK=off go build -mod=mod -trimpath -ldflags='-s -w' -o /out/notification-service ./cmd/server

FROM scratch
COPY --from=builder /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/
COPY --from=builder /out/notification-service /app/notification-service
COPY --from=builder /app/migrations /app/migrations
WORKDIR /app
USER 65532:65532
EXPOSE 3007
ENTRYPOINT ["/app/notification-service"]
