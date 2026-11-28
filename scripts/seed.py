#!/usr/bin/env python3
"""Seed a local admin, catalog, stock and order product replica through service APIs."""

import json
import os
from pathlib import Path
import secrets
import subprocess
import urllib.request


ROOT = Path(__file__).resolve().parent.parent
GATEWAY = "http://127.0.0.1:3000"
ORDER = "http://127.0.0.1:13005"


def settings() -> dict[str, str]:
    return dict(line.strip().split("=", 1) for line in (ROOT / ".env").read_text().splitlines() if "=" in line and not line.startswith("#"))


def call(url: str, method: str = "GET", data: dict | None = None, headers: dict | None = None) -> dict:
    values = dict(headers or {})
    if data is not None:
        values["Content-Type"] = "application/json"
    request = urllib.request.Request(url, json.dumps(data).encode() if data is not None else None, values, method=method)
    with urllib.request.urlopen(request, timeout=10) as response:
        return json.load(response)["data"]


def main() -> None:
    env = settings()
    email = f"admin-{secrets.token_hex(8)}@example.com"
    password = secrets.token_urlsafe(24)
    call(GATEWAY + "/api/v1/auth/signup", "POST", {"email": email, "password": password})
    subprocess.run(
        ["docker", "compose", "exec", "-T", "postgres", "psql", "-U", "postgres", "-d", "identity_db", "-q", "-c", f"UPDATE users SET role='admin' WHERE email='{email}'"],
        cwd=ROOT, check=True, stdout=subprocess.DEVNULL,
    )
    token = call(GATEWAY + "/api/v1/auth/signin", "POST", {"email": email, "password": password})["access_token"]
    auth = {"Authorization": "Bearer " + token}
    category = call(GATEWAY + "/api/v1/categories", "POST", {"name": "Samples " + secrets.token_hex(4)}, auth)
    products = []
    for name, price in (("Sample Widget", 1299), ("High Value Widget", 1_000_001)):
        product = call(GATEWAY + "/api/v1/products", "POST", {"category_id": category["id"], "name": name, "description": "Local sample", "price_minor": price, "currency": "USD"}, auth)
        call(GATEWAY + "/api/v1/inventory/stock", "POST", {"product_id": product["id"], "on_hand": 10}, auth)
        call(ORDER + "/internal/v1/replica/products", "POST", {"product_id": product["id"], "name": product["name"], "price_minor": price, "currency": "USD"}, {"X-Internal-Token": env["INTERNAL_TOKEN"]})
        products.append(product["id"])
    output = ROOT / ".seed.local.json"
    output.write_text(json.dumps({"admin_email": email, "admin_password": password, "products": products}, indent=2) + "\n")
    os.chmod(output, 0o600)
    print("Seeded one admin, one category, two products, and stock. Local credentials are in .seed.local.json")


if __name__ == "__main__":
    main()

