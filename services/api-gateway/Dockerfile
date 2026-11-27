FROM golang:1.26.0-bookworm AS builder
WORKDIR /app
COPY libs/go-common libs/go-common
COPY services/api-gateway services/api-gateway
WORKDIR /app/services/api-gateway
RUN GOWORK=off go mod download
RUN CGO_ENABLED=0 GOOS=linux go build -trimpath -ldflags='-s -w' -o /out/api-gateway ./cmd/server

FROM scratch
COPY --from=builder /etc/ssl/certs/ca-certificates.crt /etc/ssl/certs/
COPY --from=builder /out/api-gateway /api-gateway
USER 65532:65532
EXPOSE 3000
ENTRYPOINT ["/api-gateway"]

