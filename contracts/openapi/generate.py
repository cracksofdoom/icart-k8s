#!/usr/bin/env python3
"""Generate the OpenAPI document and Postman collection from one route inventory."""

import json
from pathlib import Path

HERE = Path(__file__).resolve().parent
UUID = {"type": "string", "format": "uuid"}
STRING = {"type": "string"}
INT = {"type": "integer", "format": "int64"}


def obj(properties, required=None):
    return {"type": "object", "properties": properties, "required": required or list(properties)}


SCHEMAS = {
    "Credentials": obj({"email": {"type": "string", "format": "email"}, "password": {"type": "string", "minLength": 12, "maxLength": 128}}),
    "RefreshRequest": obj({"refresh_token": {"type": "string", "minLength": 32}}),
    "CartItem": obj({"product_id": UUID, "quantity": {"type": "integer", "minimum": 1, "maximum": 100}}),
    "CartQuantity": obj({"quantity": {"type": "integer", "minimum": 1, "maximum": 100}}),
    "CartMerge": obj({"guest_id": UUID}),
    "ProductWrite": obj({"category_id": UUID, "name": {"type": "string", "minLength": 2}, "description": STRING, "price_minor": {"type": "integer", "minimum": 0}, "currency": {"type": "string", "minLength": 3, "maxLength": 3}}, ["category_id", "name", "price_minor", "currency"]),
    "CategoryWrite": obj({"name": {"type": "string", "minLength": 2}}),
    "StockWrite": obj({"product_id": UUID, "on_hand": {"type": "integer", "minimum": 0}}),
    "ReserveItem": obj({"product_id": UUID, "quantity": {"type": "integer", "minimum": 1, "maximum": 1000000}}),
    "ReserveRequest": obj({"order_id": UUID, "items": {"type": "array", "items": {"$ref": "#/components/schemas/ReserveItem"}, "minItems": 1, "maxItems": 100}}),
    "OrderItem": obj({"product_id": UUID, "quantity": {"type": "integer", "minimum": 1}}),
    "OrderCreate": obj({"items": {"type": "array", "items": {"$ref": "#/components/schemas/OrderItem"}, "minItems": 1}, "phone": STRING, "email": {"type": "string", "format": "email"}}),
    "ReplicaProduct": obj({"product_id": UUID, "name": STRING, "price_minor": INT, "currency": STRING}),
    "PaymentIntent": obj({"order_id": UUID, "amount_minor": {"type": "integer", "minimum": 1}, "currency": {"type": "string", "minLength": 3, "maxLength": 3}, "phone": STRING}),
}

P = "{{productId}}"
C = "{{categoryId}}"
O = "{{orderId}}"
R = "{{reservationId}}"
PAY = "{{paymentId}}"
ITEM = "{{cartItemId}}"


def op(service, method, path, name, status=200, auth=None, body=None, example=None, base="gatewayUrl", note="", query=None, headers=None):
    return dict(service=service, method=method, path=path, name=name, status=status, auth=auth,
                body=body, example=example, base=base, note=note, query=query or [], headers=headers or [])


OPS = [
    op("Identity", "POST", "/api/v1/auth/signup", "Sign up", 201, body="Credentials", example={"email": "{{email}}", "password": "{{password}}"}),
    op("Identity", "POST", "/api/v1/auth/signin", "Sign in", body="Credentials", example={"email": "{{email}}", "password": "{{password}}"}),
    op("Identity", "POST", "/api/v1/auth/refresh", "Refresh tokens", body="RefreshRequest", example={"refresh_token": "{{refreshToken}}"}),
    op("Identity", "POST", "/api/v1/auth/logout", "Log out", 204, body="RefreshRequest", example={"refresh_token": "{{refreshToken}}"}),
    op("Cart", "GET", "/api/v1/cart", "Get cart", auth="bearer"),
    op("Cart", "POST", "/api/v1/cart/items", "Add item", auth="bearer", body="CartItem", example={"product_id": P, "quantity": 1}),
    op("Cart", "PUT", "/api/v1/cart/items/{id}", "Set item quantity", auth="bearer", body="CartQuantity", example={"quantity": 2}),
    op("Cart", "DELETE", "/api/v1/cart/items/{id}", "Remove item", 204, auth="bearer"),
    op("Cart", "DELETE", "/api/v1/cart", "Clear cart", 204, auth="bearer"),
    op("Cart", "POST", "/api/v1/cart/merge", "Merge guest cart", auth="bearer", body="CartMerge", example={"guest_id": "{{guestId}}"}),
    op("Catalog", "GET", "/api/v1/products", "List products", query=[("limit", "20", False), ("cursor", "{{cursor}}", True), ("category_id", C, True), ("name", "{{searchName}}", True)]),
    op("Catalog", "GET", "/api/v1/products/{id}", "Get product"),
    op("Catalog", "POST", "/api/v1/products", "Create product", 201, "admin", "ProductWrite", {"category_id": C, "name": "Example product", "description": "Product description", "price_minor": 1000, "currency": "UGX"}),
    op("Catalog", "PATCH", "/api/v1/products/{id}", "Update product", auth="admin", body="ProductWrite", example={"category_id": C, "name": "Updated product", "description": "Updated description", "price_minor": 1500, "currency": "UGX"}, note="Full product payload is required."),
    op("Catalog", "GET", "/api/v1/categories", "List categories"),
    op("Catalog", "POST", "/api/v1/categories", "Create category", 201, "admin", "CategoryWrite", {"name": "Example category"}),
    op("Inventory", "POST", "/api/v1/inventory/stock", "Set stock", auth="admin", body="StockWrite", example={"product_id": P, "on_hand": 10}),
    op("Inventory", "GET", "/api/v1/inventory/stock/{id}", "Get stock", auth="admin"),
    op("Inventory", "POST", "/api/v1/inventory/reservations", "Reserve stock", 201, "internal", "ReserveRequest", {"order_id": O, "items": [{"product_id": P, "quantity": 1}]}, "inventoryUrl", "Internal endpoint; call inventory directly."),
    op("Inventory", "POST", "/api/v1/inventory/reservations/{id}/release", "Release reservation", auth="internal", base="inventoryUrl", note="Internal endpoint; call inventory directly."),
    op("Inventory", "POST", "/api/v1/inventory/reservations/{id}/commit", "Commit reservation", auth="internal", base="inventoryUrl", note="Internal endpoint; call inventory directly."),
    op("Order", "POST", "/api/v1/orders", "Create order", 202, "bearer", "OrderCreate", {"items": [{"product_id": P, "quantity": 1}], "phone": "{{phone}}", "email": "{{email}}"}, headers=[("Idempotency-Key", "{{orderIdempotencyKey}}")]),
    op("Order", "GET", "/api/v1/orders/{id}", "Get order", auth="bearer"),
    op("Order", "POST", "/internal/v1/replica/products", "Upsert product replica", auth="internal", body="ReplicaProduct", example={"product_id": P, "name": "Example product", "price_minor": 1000, "currency": "UGX"}, base="orderUrl", note="Internal endpoint; call order directly."),
    op("Payment", "POST", "/api/v1/payments/intents", "Create payment intent", 201, "internal", "PaymentIntent", {"order_id": O, "amount_minor": 1000, "currency": "UGX", "phone": "{{phone}}"}, "paymentUrl", "Payment is not routed by the gateway.", headers=[("Idempotency-Key", "{{paymentIdempotencyKey}}")]),
    op("Payment", "GET", "/api/v1/payments/{id}", "Get payment", auth="internal", base="paymentUrl"),
    op("Payment", "POST", "/api/v1/payments/{id}/refund", "Refund payment", 503, auth="internal", base="paymentUrl", note="Currently returns 503 while refunds are unsupported."),
]

BASES = {
    "gatewayUrl": ("Gateway", 3000, 3000),
    "identityUrl": ("Identity", 13001, 3001),
    "cartUrl": ("Cart", 13002, 3002),
    "inventoryUrl": ("Inventory", 13003, 3003),
    "catalogUrl": ("Catalog", 13004, 3004),
    "orderUrl": ("Order", 13005, 3005),
    "paymentUrl": ("Payment", 13006, 3006),
    "notificationUrl": ("Notification", 13007, 3007),
}

VARS = {
    "accessToken": "", "adminToken": "", "refreshToken": "", "internalToken": "",
    "email": "customer@example.com", "password": "change-this-password", "phone": "256700000000",
    "guestId": "11111111-1111-4111-8111-111111111111",
    "productId": "00000000-0000-0000-0000-000000000000",
    "categoryId": "00000000-0000-0000-0000-000000000000",
    "cartItemId": "00000000-0000-0000-0000-000000000000",
    "orderId": "00000000-0000-0000-0000-000000000000",
    "reservationId": "00000000-0000-0000-0000-000000000000",
    "paymentId": "00000000-0000-0000-0000-000000000000",
    "cursor": "", "searchName": "",
    "orderIdempotencyKey": "order-example-001", "paymentIdempotencyKey": "payment-example-001",
}


def request_url(entry):
    path = entry["path"]
    variable = {"/api/v1/cart/items/{id}": ITEM, "/api/v1/products/{id}": P,
                "/api/v1/inventory/stock/{id}": P,
                "/api/v1/inventory/reservations/{id}/release": R,
                "/api/v1/inventory/reservations/{id}/commit": R,
                "/api/v1/orders/{id}": O, "/api/v1/payments/{id}": PAY}.get(path)
    if variable:
        path = path.replace("{id}", variable)
    url = "{{" + entry["base"] + "}}" + path
    enabled = [f"{key}={value}" for key, value, disabled in entry["query"] if not disabled]
    if enabled:
        url += "?" + "&".join(enabled)
    return url


def collection_request(entry):
    headers = [{"key": key, "value": value, "type": "text"} for key, value in entry["headers"]]
    if entry["auth"] in ("bearer", "admin"):
        token = "adminToken" if entry["auth"] == "admin" else "accessToken"
        headers.append({"key": "Authorization", "value": "Bearer {{" + token + "}}", "type": "text"})
    elif entry["auth"] == "internal":
        headers.append({"key": "X-Internal-Token", "value": "{{internalToken}}", "type": "text"})
    request = {"method": entry["method"], "header": headers, "url": request_url(entry),
               "description": entry["note"] or f"{entry['service']} service; expected success: {entry['status']}."}
    if entry["query"]:
        request["url"] = {"raw": request["url"], "query": [{"key": k, "value": v, "disabled": disabled} for k, v, disabled in entry["query"]]}
    if entry["body"]:
        headers.append({"key": "Content-Type", "value": "application/json", "type": "text"})
        request["body"] = {"mode": "raw", "raw": json.dumps(entry["example"], indent=2), "options": {"raw": {"language": "json"}}}
    return {"name": entry["name"], "request": request, "response": []}


def generate_collection():
    folders = []
    for service in ("Identity", "Cart", "Catalog", "Inventory", "Order", "Payment"):
        folders.append({"name": service, "item": [collection_request(e) for e in OPS if e["service"] == service]})
    guest = []
    for entry in OPS:
        if entry["service"] == "Cart" and entry["name"] != "Merge guest cart":
            e = {**entry, "auth": None, "name": entry["name"] + " (guest)"}
            item = collection_request(e)
            item["request"]["header"].append({"key": "X-Guest-ID", "value": "{{guestId}}", "type": "text"})
            guest.append(item)
    folders.append({"name": "Cart (guest)", "item": guest})
    health = []
    for base, (service, _, _) in BASES.items():
        health.append({"name": service, "item": [collection_request(op(service, "GET", path, name, base=base))
                           for path, name in (("/healthz", "Liveness"), ("/readyz", "Readiness"))]})
    folders.append({"name": "Health", "item": health})
    return {
        "info": {"name": "iCart microservices", "description": "Gateway APIs plus direct internal service APIs and all health endpoints. See README.md for setup and variables.", "schema": "https://schema.getpostman.com/json/collection/v2.1.0/collection.json"},
        "item": folders,
        "variable": [{"key": k, "value": v, "type": "string"} for k, v in {**{base: f"http://127.0.0.1:{host}" for base, (_, host, _) in BASES.items()}, **VARS}.items()],
    }


def generate_openapi():
    paths = {}
    for e in OPS:
        operation = {"tags": [e["service"]], "summary": e["name"], "operationId": e["service"].lower() + e["name"].title().replace(" ", ""),
                     "responses": {str(e["status"]): {"description": "Refunds unavailable" if e["status"] == 503 else "Success"}}}
        if e["note"]:
            operation["description"] = e["note"]
        if e["base"] != "gatewayUrl":
            operation["servers"] = [{"url": f"http://127.0.0.1:{BASES[e['base']][1]}", "description": e["service"] + " direct"}]
        if e["service"] == "Cart" and e["name"] != "Merge guest cart":
            operation["security"] = [{"bearerAuth": []}, {"guestId": []}]
        elif e["auth"]:
            operation["security"] = [{"internalToken": []}] if e["auth"] == "internal" else [{"bearerAuth": []}]
        else:
            operation["security"] = []
        parameters = []
        if "{id}" in e["path"]:
            parameters.append({"in": "path", "name": "id", "required": True, "schema": UUID})
        for key, value, disabled in e["query"]:
            schema = {"type": "integer", "minimum": 1, "maximum": 100} if key == "limit" else UUID if key in ("cursor", "category_id") else STRING
            parameters.append({"in": "query", "name": key, "required": False, "schema": schema})
        for key, _ in e["headers"]:
            parameters.append({"in": "header", "name": key, "required": True, "schema": STRING})
        if parameters:
            operation["parameters"] = parameters
        if e["body"]:
            operation["requestBody"] = {"required": True, "content": {"application/json": {"schema": {"$ref": "#/components/schemas/" + e["body"]}}}}
        paths.setdefault(e["path"], {})[e["method"].lower()] = operation
    for path, summary in (("/healthz", "Liveness"), ("/readyz", "Readiness")):
        paths[path] = {"get": {"tags": ["Health"], "summary": summary, "operationId": summary.lower(),
                               "servers": [{"url": f"http://127.0.0.1:{host}", "description": service} for base, (service, host, _) in BASES.items()],
                               "responses": {"200": {"description": "Healthy"}, "503": {"description": "Unavailable"}}}}
    return {"openapi": "3.0.3", "info": {"title": "iCart microservices API", "version": "1.0.0", "description": "All HTTP routes exposed by the Rust services. Internal routes use direct service URLs."},
            "servers": [{"url": "http://127.0.0.1:3000", "description": "API gateway"}], "paths": paths,
            "components": {"securitySchemes": {"bearerAuth": {"type": "http", "scheme": "bearer", "bearerFormat": "JWT"},
                                               "internalToken": {"type": "apiKey", "in": "header", "name": "X-Internal-Token"},
                                               "guestId": {"type": "apiKey", "in": "header", "name": "X-Guest-ID"}}, "schemas": SCHEMAS}}


def generate_environment(name, docker=False):
    values = {base: (f"http://{service.lower()}-service:{container}" if docker and base != "gatewayUrl" else
                     "http://api-gateway:3000" if docker else f"http://127.0.0.1:{host}")
              for base, (service, host, container) in BASES.items()}
    values.update(VARS)
    return {
        "name": name,
        "values": [{"key": k, "value": v, "type": "default", "enabled": True} for k, v in values.items()],
        "variables": [{"name": k, "value": v, "enabled": True} for k, v in values.items()],
        "_postman_variable_scope": "environment",
    }


def write(name, value):
    (HERE / name).write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n")


if __name__ == "__main__":
    write("icart.openapi.json", generate_openapi())
    write("icart.postman_collection.json", generate_collection())
    write("icart.local.postman_environment.json", generate_environment("iCart Local Compose"))
    write("icart.docker.postman_environment.json", generate_environment("iCart Docker network", True))
