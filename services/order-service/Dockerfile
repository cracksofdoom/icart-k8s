FROM golang:1.26.0-bookworm AS builder
WORKDIR /app
COPY libs/go-common/go.mod libs/go-common/go.mod
COPY services/order-service/go.mod services/order-service/go.mod
COPY services/order-service/go.sum services/order-service/go.sum
WORKDIR /app/services/order-service
COPY services/order-service/vendor /app/services/order-service/vendor
COPY libs/go-common /app/libs/go-common
COPY services/order-service /app/services/order-service
RUN CGO_ENABLED=0 GOOS=linux GOWORK=off go build -mod=vendor -trimpath -ldflags='-s -w' -o /out/order-service ./cmd/server

FROM scratch
COPY --from=builder /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/
COPY --from=builder /out/order-service /app/order-service
COPY --from=builder /app/services/order-service/migrations /app/migrations
WORKDIR /app
USER 65532:65532
EXPOSE 3005
ENTRYPOINT ["/app/order-service"]

