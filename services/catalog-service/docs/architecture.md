# Architecture

Catalog owns `categories` and `products` in `catalog_db`. Product reads use a Redis cache; Redis failure falls back to Postgres. Writes invalidate the product key. No other service accesses catalog tables. The product ID and price are intended to be replicated into order service through catalog events in a later slice. Catalog has no checkout saga step.

