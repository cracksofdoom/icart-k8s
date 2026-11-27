FROM golang:1.26.0-bookworm AS builder
WORKDIR /app
COPY libs/go-common/go.mod libs/go-common/go.mod
COPY services/api-gateway/go.mod services/api-gateway/go.mod
COPY services/api-gateway/go.sum services/api-gateway/go.sum
WORKDIR /app/services/api-gateway
RUN GOWORK=off go mod download
COPY libs/go-common /app/libs/go-common
COPY services/api-gateway /app/services/api-gateway
RUN CGO_ENABLED=0 GOOS=linux go build -trimpath -ldflags='-s -w' -o /out/api-gateway ./cmd/server

FROM scratch
COPY --from=builder /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/
COPY --from=builder /out/api-gateway /api-gateway
USER 65532:65532
EXPOSE 3000
ENTRYPOINT ["/api-gateway"]

