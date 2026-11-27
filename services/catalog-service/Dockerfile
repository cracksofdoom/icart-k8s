FROM golang:1.26.0-bookworm AS builder
WORKDIR /app
COPY libs/go-common libs/go-common
COPY services/catalog-service services/catalog-service
WORKDIR /app/services/catalog-service
RUN GOWORK=off go mod download
RUN CGO_ENABLED=0 GOOS=linux go build -trimpath -ldflags='-s -w' -o /out/catalog-service ./cmd/server

FROM scratch
COPY --from=builder /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/
COPY --from=builder /out/catalog-service /app/catalog-service
COPY --from=builder /app/services/catalog-service/migrations /app/migrations
WORKDIR /app
USER 65532:65532
EXPOSE 3004
ENTRYPOINT ["/app/catalog-service"]

