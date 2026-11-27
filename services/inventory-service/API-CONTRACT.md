# Inventory API contract

Stock routes require an admin bearer JWT. Reservation routes require `X-Internal-Token`. Success responses use `{ "data": ... }`; errors use `code`, `message`, `request_id`, `details`.

| Method | Path | Body | Success | Errors |
| --- | --- | --- | --- | --- |
| POST | `/api/v1/inventory/stock` | `{product_id,on_hand}` | 200 stock | 400, 401, 409 |
| GET | `/api/v1/inventory/stock/{id}` | none | 200 stock | 401, 404 |
| POST | `/api/v1/inventory/reservations` | `{order_id,items:[{product_id,quantity}]}` | 201 reservation | 400, 401, 404, 409 |
| POST | `/api/v1/inventory/reservations/{id}/release` | none | 200 reservation | 401, 404, 409 |
| POST | `/api/v1/inventory/reservations/{id}/commit` | none | 200 reservation | 401, 404, 409 |
| GET | `/healthz` | none | 200 | none |
| GET | `/readyz` | none | 200 | 503 |

`409 CONFLICT` on reserve means insufficient stock or an incompatible prior transition.

