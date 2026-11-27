# Architecture

Payment owns `payment_intents`, `refunds`, `audit_log`, and `outbox` in `payment_db`. The service records a pending intent before calling the mock provider, then records the result and event in one transaction. A provider adapter must honor the idempotency key before real payment use. Order service orchestrates the checkout saga; payment only charges and refunds.

