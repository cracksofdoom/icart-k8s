# Payment client guide

Payment is internal only. Order service calls it with the shared internal token and a stable idempotency key derived from the order ID. Currency is a three-letter code and money is an integer count of minor units. Repeating the charge or refund after a timeout is safe.

