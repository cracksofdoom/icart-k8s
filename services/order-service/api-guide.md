# Order client guide

Pass the identity access token and a unique, stable `Idempotency-Key` on checkout. The 202 response contains a `PENDING` order. Poll `GET /api/v1/orders/{id}` until the state is `CONFIRMED`, `CANCELLED`, or `FAILED`.

```sh
curl -X POST http://localhost:3000/api/v1/orders -H 'Authorization: Bearer <token>' -H 'Idempotency-Key: checkout-12345678' -H 'Content-Type: application/json' -d '{"items":[{"product_id":"00000000-0000-0000-0000-000000000001","quantity":1}],"phone":"+256781230949","email":"buyer@example.com"}'
```

