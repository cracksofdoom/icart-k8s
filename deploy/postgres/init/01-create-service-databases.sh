#!/usr/bin/env bash
set -euo pipefail

# Runs once when the Postgres volume is first initialized.
for service in identity inventory payment catalog order notification; do
  variable="${service^^}_DB_PASSWORD"
  password="${!variable:?missing database password}"
  role="${service}_app"
  database="${service}_db"

  psql --username "$POSTGRES_USER" --dbname postgres \
    --set=ON_ERROR_STOP=1 --set=role="$role" --set=password="$password" \
    --set=database="$database" <<'SQL'
SELECT format('CREATE ROLE %I LOGIN PASSWORD %L', :'role', :'password')
WHERE NOT EXISTS (SELECT 1 FROM pg_roles WHERE rolname = :'role') \gexec
SELECT format('CREATE DATABASE %I OWNER %I', :'database', :'role')
WHERE NOT EXISTS (SELECT 1 FROM pg_database WHERE datname = :'database') \gexec
SELECT format('REVOKE CONNECT ON DATABASE %I FROM PUBLIC', :'database') \gexec
SQL
done

psql --username "$POSTGRES_USER" --dbname postgres --set=ON_ERROR_STOP=1 <<'SQL'
REVOKE CONNECT ON DATABASE postgres FROM PUBLIC;
REVOKE CONNECT ON DATABASE template1 FROM PUBLIC;
SQL

