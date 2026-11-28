# Order API contract

Success responses use `{ "data": ... }`; errors use `code`, `message`, `request_id`, `details`.

| Method | Path | Request | Response | Errors |
| --- | --- | --- | --- | --- |
| POST | `/api/v1/orders` | Bearer JWT, `Idempotency-Key`, `{items:[{product_id,quantity}],phone,email}` | 202 order snapshot and state | 400, 401, 409 |
| GET | `/api/v1/orders/{id}` | Bearer JWT | 200 order snapshot and state | 400, 401, 403, 404 |
| POST | `/internal/v1/replica/products` | `X-Internal-Token`, `{product_id,name,price_minor,currency}` | 200 snapshot | 400, 401 |
| GET | `/healthz` | none | 200 | none |
| GET | `/readyz` | none | 200 | 503 |

`POST /api/v1/orders` requires a local product snapshot for every item, a Ugandan mobile number, and an email address. Totals must be 500–10,000,000 UGX. It never calls catalog. Reusing an idempotency key with a different request returns 409. States are PENDING, STOCK_RESERVED, PAID, CONFIRMED, CANCELLED, and FAILED.

