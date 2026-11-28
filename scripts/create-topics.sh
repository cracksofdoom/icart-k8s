#!/bin/sh
set -eu

for topic in catalog.product.created catalog.product.updated order.order.created order.order.stock_reserved order.order.paid order.order.confirmed order.order.cancelled order.order.failed inventory.stock.reserved inventory.stock.committed inventory.stock.released payment.payment.succeeded payment.payment.failed payment.refund.succeeded notification.delivery.dead; do
  docker compose exec -T kafka /opt/kafka/bin/kafka-topics.sh --bootstrap-server kafka:29092 --create --if-not-exists --topic "$topic" --partitions 3 --replication-factor 1
done
