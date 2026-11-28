# Payment API contract

All routes except health require `X-Internal-Token`. `POST /api/v1/payments/intents` also requires an `Idempotency-Key` of 8–128 bytes. Success responses use `{ "data": ... }`; errors use `code`, `message`, `request_id`, `details`.

| Method | Path | Body | Response | Errors |
| --- | --- | --- | --- | --- |
| POST | `/api/v1/payments/intents` | `{order_id,amount_minor,currency:"UGX",phone}` | 201 payment with `pending`, `succeeded`, or `failed` status | 400, 401, 409, 503 |
| GET | `/api/v1/payments/{id}` | none | 200 payment | 401, 404 |
| POST | `/api/v1/payments/{id}/refund` | none | 503 until MarzPay supports refunds | 401, 503 |
| GET | `/healthz` | none | 200 | none |
| GET | `/readyz` | none | 200 | 503 |

The amount is 500–10,000,000 UGX. The phone must be a Ugandan mobile number. Repeating a request with the same idempotency key and body reconciles the existing collection. A key reused with a different body returns 409. Provider timeouts leave the payment pending for retry.
