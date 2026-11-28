# Architecture

Payment owns `payment_intents`, `refunds`, `audit_log`, and `outbox` in `payment_db`. It persists the intent and a stable MarzPay UUID v4 reference before requesting a mobile money collection. Repeated checkout calls reconcile the collection by reference or transaction UUID. The provider's collection details response must match the merchant reference, amount, and UGX currency before a final state is stored. Final states and outbox events are written in one transaction.

The order saga retains reserved stock while a collection is pending, then commits stock after verified success or releases it after verified failure. MarzPay does not expose a merchant refund operation, so the refund route returns 503 and emits no refund event.
