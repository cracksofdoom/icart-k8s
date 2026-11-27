# Catalog API contract

All success responses use `{ "data": ... }`; errors use `code`, `message`, `request_id`, and optional `details`.

| Method | Path | Request or query | Response | Errors |
| --- | --- | --- | --- | --- |
| GET | `/api/v1/products` | `limit` 1–100, `cursor` UUID, `category_id` UUID, `name` substring | 200 `{items,next_cursor}` | 400 INVALID_REQUEST |
| GET | `/api/v1/products/{id}` | none | 200 product | 400 INVALID_REQUEST, 404 NOT_FOUND |
| POST | `/api/v1/products` | category_id, name, description, price_minor, currency | 201 product | 400 INVALID_REQUEST, 401 UNAUTHORIZED, 403 FORBIDDEN |
| PATCH | `/api/v1/products/{id}` | full product fields as above | 200 product | 400 INVALID_REQUEST, 401 UNAUTHORIZED, 403 FORBIDDEN, 404 NOT_FOUND |
| GET | `/api/v1/categories` | none | 200 category array | 500 INTERNAL |
| POST | `/api/v1/categories` | name | 201 category | 400 INVALID_REQUEST, 401 UNAUTHORIZED, 403 FORBIDDEN, 409 CONFLICT |
| GET | `/healthz` | none | 200 | none |
| GET | `/readyz` | none | 200 | 503 UNAVAILABLE |

Money is integer minor units with an ISO 4217 currency code. UUIDv7 IDs support cursor ordering.

