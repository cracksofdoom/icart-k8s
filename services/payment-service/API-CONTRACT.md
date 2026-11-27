# Payment API contract

All routes except health require `X-Internal-Token`. `POST /api/v1/payments/intents` also requires an `Idempotency-Key` of 8–128 bytes. Success responses use `{ "data": ... }`; errors use `code`, `message`, `request_id`, `details`.

| Method | Path | Body | Response | Errors |
| --- | --- | --- | --- | --- |
| POST | `/api/v1/payments/intents` | `{order_id,amount_minor,currency}` | 201 payment with `succeeded` or `failed` status | 400, 401, 409 |
| GET | `/api/v1/payments/{id}` | none | 200 payment | 401, 404 |
| POST | `/api/v1/payments/{id}/refund` | none | 200 refund | 401, 404, 409 |
| GET | `/healthz` | none | 200 | none |
| GET | `/readyz` | none | 200 | 503 |

The mock provider declines amounts over 1,000,000 minor units. A repeated request with the same idempotency key and body returns the stored payment. A key reused with a different body returns 409.

