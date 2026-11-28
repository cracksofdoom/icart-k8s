#!/usr/bin/env python3
"""Exercise a real MarzPay checkout through the gateway."""

import json
import os
from pathlib import Path
import secrets
import time
import urllib.request


ROOT = Path(__file__).resolve().parent.parent
BASE = os.getenv("ICART_GATEWAY_URL", "http://127.0.0.1:3000")
SEED_FILE = ROOT / os.getenv("ICART_SEED_FILE", ".seed.local.json")


def call(path: str, method: str = "GET", data: dict | None = None, headers: dict | None = None) -> dict:
    values = dict(headers or {})
    if data is not None:
        values["Content-Type"] = "application/json"
    request = urllib.request.Request(BASE + path, json.dumps(data).encode() if data is not None else None, values, method=method)
    with urllib.request.urlopen(request, timeout=10) as response:
        return json.load(response)["data"]


def wait_order(order_id: str, token: str, expected: str) -> dict:
    deadline = time.monotonic() + 600
    while time.monotonic() < deadline:
        order = call("/api/v1/orders/" + order_id, headers={"Authorization": "Bearer " + token})
        if order["state"] in ("CONFIRMED", "CANCELLED", "FAILED"):
            assert order["state"] == expected, f"expected {expected}, got {order['state']}"
            return order
        time.sleep(1)
    raise TimeoutError(f"order {order_id} did not reach {expected}")


def main() -> None:
    phone = os.environ.get("ICART_TEST_PHONE")
    email = os.environ.get("ICART_TEST_EMAIL")
    if not phone or not email:
        raise SystemExit("ICART_TEST_PHONE and ICART_TEST_EMAIL are required for a real payment test")
    seed = json.loads(SEED_FILE.read_text())
    admin_token = call("/api/v1/auth/signin", "POST", {"email": seed["admin_email"], "password": seed["admin_password"]})["access_token"]
    password = secrets.token_urlsafe(24)
    call("/api/v1/auth/signup", "POST", {"email": email, "password": password})
    token = call("/api/v1/auth/signin", "POST", {"email": email, "password": password})["access_token"]
    for product_id, expected in [(seed["products"][0], "CONFIRMED")]:
        stock_before = call("/api/v1/inventory/stock/" + product_id, headers={"Authorization": "Bearer " + admin_token})
        order = call("/api/v1/orders", "POST", {"items": [{"product_id": product_id, "quantity": 1}], "phone": phone, "email": email}, {"Authorization": "Bearer " + token, "Idempotency-Key": "checkout-" + secrets.token_hex(12)})
        wait_order(order["id"], token, expected)
        stock_after = call("/api/v1/inventory/stock/" + product_id, headers={"Authorization": "Bearer " + admin_token})
        if expected == "CONFIRMED":
            assert stock_after["on_hand"] == stock_before["on_hand"] - 1
        else:
            assert stock_after["on_hand"] == stock_before["on_hand"]
        assert stock_after["reserved"] == stock_before["reserved"]
        print(f"{expected.lower()} checkout passed")


if __name__ == "__main__":
    main()
