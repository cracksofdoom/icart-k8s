#!/bin/sh
# Creates icart-service-secrets from the root .env file (written by make setup).
# Usage: sh deploy/k8s/scripts/create-secrets.sh
set -eu

ENV_FILE="${ENV_FILE:-.env}"
NS="${K8S_NAMESPACE:-icart}"
CTX="${K8S_CONTEXT:-kind-icart}"

test -f "$ENV_FILE" || { echo "$ENV_FILE not found, run make setup first" >&2; exit 1; }

set -a
. "$ENV_FILE"
set +a

kubectl --context "$CTX" create namespace "$NS" --dry-run=client -o yaml | kubectl --context "$CTX" apply -f -

kubectl --context "$CTX" --namespace "$NS" create secret generic icart-service-secrets \
  --from-literal=JWT_SECRET="${JWT_SECRET:?}" \
  --from-literal=INTERNAL_TOKEN="${INTERNAL_TOKEN:?}" \
  --from-literal=POSTGRES_PASSWORD="${POSTGRES_PASSWORD:?}" \
  --from-literal=IDENTITY_DB_PASSWORD="${IDENTITY_DB_PASSWORD:?}" \
  --from-literal=INVENTORY_DB_PASSWORD="${INVENTORY_DB_PASSWORD:?}" \
  --from-literal=PAYMENT_DB_PASSWORD="${PAYMENT_DB_PASSWORD:?}" \
  --from-literal=CATALOG_DB_PASSWORD="${CATALOG_DB_PASSWORD:?}" \
  --from-literal=ORDER_DB_PASSWORD="${ORDER_DB_PASSWORD:?}" \
  --from-literal=NOTIFICATION_DB_PASSWORD="${NOTIFICATION_DB_PASSWORD:?}" \
  --from-literal=MARZPAY_API_KEY="${MARZPAY_API_KEY:-}" \
  --from-literal=MARZPAY_API_SECRET="${MARZPAY_API_SECRET:-}" \
  --from-literal=SMTP_HOST="${SMTP_HOST:-}" \
  --from-literal=SMTP_USERNAME="${SMTP_USERNAME:-}" \
  --from-literal=SMTP_PASSWORD="${SMTP_PASSWORD:-}" \
  --from-literal=SMTP_FROM="${SMTP_FROM:-}" \
  --from-literal=SMS_USERNAME="${SMS_USERNAME:-}" \
  --from-literal=SMS_PASSWORD="${SMS_PASSWORD:-}" \
  --from-literal=SMS_SENDER_ID="${SMS_SENDER_ID:-}" \
  --dry-run=client -o yaml | kubectl --context "$CTX" --namespace "$NS" apply -f -
