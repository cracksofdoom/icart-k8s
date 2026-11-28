#!/bin/sh
set -eu

while IFS= read -r topic; do
  test -n "$topic" || continue
  docker compose exec -T kafka /opt/kafka/bin/kafka-topics.sh --bootstrap-server kafka:29092 --create --if-not-exists --topic "$topic" --partitions 3 --replication-factor 1 </dev/null
done < contracts/events/topics.txt
