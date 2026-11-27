# Cart API contract

Provide either `Authorization: Bearer <access token>` or `X-Guest-ID: <UUIDv4>` on each cart request. Merge requires a bearer token. Success responses use `{ "data": ... }`; errors use `code`, `message`, `request_id`, and `details`.

| Method | Path | Body | Success | Errors |
| --- | --- | --- | --- | --- |
| GET | `/api/v1/cart` | none | 200 `{items:[{product_id,quantity}]}` | 401 UNAUTHORIZED |
| POST | `/api/v1/cart/items` | `product_id`, `quantity` 1–100 | 200 cart | 400 INVALID_REQUEST, 401 UNAUTHORIZED |
| PUT | `/api/v1/cart/items/{id}` | `quantity` 1–100 | 200 cart | 400 INVALID_REQUEST, 401 UNAUTHORIZED |
| DELETE | `/api/v1/cart/items/{id}` | none | 204 | 401 UNAUTHORIZED |
| DELETE | `/api/v1/cart` | none | 204 | 401 UNAUTHORIZED |
| POST | `/api/v1/cart/merge` | `guest_id` UUIDv4 | 200 cart | 400 INVALID_REQUEST, 401 UNAUTHORIZED |
| GET | `/healthz` | none | 200 | none |
| GET | `/readyz` | none | 200 | 503 UNAVAILABLE |

