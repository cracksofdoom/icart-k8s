#!/usr/bin/env python3
"""Seed local data and wait for catalog events to reach the order replica."""

import json
import os
from pathlib import Path
import secrets
import subprocess
import time
import urllib.request


ROOT = Path(__file__).resolve().parent.parent
GATEWAY = os.getenv("ICART_GATEWAY_URL", "http://127.0.0.1:3000")
SEED_FILE = ROOT / os.getenv("ICART_SEED_FILE", ".seed.local.json")


def database_command(database: str, sql: str) -> list[str]:
    if os.getenv("ICART_RUNTIME") == "k8s":
        return ["kubectl", "--context", os.getenv("K8S_CONTEXT", "kind-icart"), "-n", os.getenv("K8S_NAMESPACE", "icart"), "exec", "statefulset/postgres", "--", "psql", "-U", "postgres", "-d", database, "-Atc", sql]
    return ["docker", "compose", "exec", "-T", "postgres", "psql", "-U", "postgres", "-d", database, "-Atc", sql]
def wait_for_replica(product_id: str) -> None:
    for _ in range(40):
        result = subprocess.run(
            database_command("order_db", f"SELECT count(*) FROM product_replica WHERE product_id='{product_id}'"),
            cwd=ROOT, check=True, capture_output=True, text=True,
        )
        if result.stdout.strip() == "1":
            return
        time.sleep(0.5)
    raise RuntimeError(f"catalog event did not reach order replica for product {product_id}")


def call(url: str, method: str = "GET", data: dict | None = None, headers: dict | None = None) -> dict:
    values = dict(headers or {})
    if data is not None:
        values["Content-Type"] = "application/json"
    request = urllib.request.Request(url, json.dumps(data).encode() if data is not None else None, values, method=method)
    with urllib.request.urlopen(request, timeout=10) as response:
        return json.load(response)["data"]


def main() -> None:
    email = f"admin-{secrets.token_hex(8)}@example.com"
    password = secrets.token_urlsafe(24)
    call(GATEWAY + "/api/v1/auth/signup", "POST", {"email": email, "password": password})
    subprocess.run(
        database_command("identity_db", f"UPDATE users SET role='admin' WHERE email='{email}'"),
        cwd=ROOT, check=True, stdout=subprocess.DEVNULL,
    )
    token = call(GATEWAY + "/api/v1/auth/signin", "POST", {"email": email, "password": password})["access_token"]
    auth = {"Authorization": "Bearer " + token}
    category = call(GATEWAY + "/api/v1/categories", "POST", {"name": "Samples " + secrets.token_hex(4)}, auth)
    products = []
    for name, price in (("Sample Widget", 1299), ("High Value Widget", 1_000_001)):
        product = call(GATEWAY + "/api/v1/products", "POST", {"category_id": category["id"], "name": name, "description": "Local sample", "price_minor": price, "currency": "UGX"}, auth)
        call(GATEWAY + "/api/v1/inventory/stock", "POST", {"product_id": product["id"], "on_hand": 10}, auth)
        wait_for_replica(product["id"])
        products.append(product["id"])
    output = SEED_FILE
    output.write_text(json.dumps({"admin_email": email, "admin_password": password, "products": products}, indent=2) + "\n")
    os.chmod(output, 0o600)
    print(f"Seeded one admin, one category, two products, and stock. Local credentials are in {output.name}")


if __name__ == "__main__":
    main()
