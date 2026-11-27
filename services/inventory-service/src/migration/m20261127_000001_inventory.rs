pub async fn up(pool: &sqlx::PgPool) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(r#"
        CREATE TABLE IF NOT EXISTS stock (
            product_id uuid PRIMARY KEY,
            on_hand bigint NOT NULL CHECK (on_hand >= 0),
            reserved bigint NOT NULL DEFAULT 0 CHECK (reserved >= 0 AND reserved <= on_hand),
            created_at timestamptz NOT NULL DEFAULT now(),
            updated_at timestamptz NOT NULL DEFAULT now()
        );
        CREATE TABLE IF NOT EXISTS reservation_batches (
            order_id uuid PRIMARY KEY,
            status text NOT NULL CHECK (status IN ('reserved','released','committed')),
            created_at timestamptz NOT NULL DEFAULT now(),
            updated_at timestamptz NOT NULL DEFAULT now()
        );
        CREATE TABLE IF NOT EXISTS reservations (
            id uuid PRIMARY KEY,
            order_id uuid NOT NULL REFERENCES reservation_batches(order_id),
            product_id uuid NOT NULL REFERENCES stock(product_id),
            quantity bigint NOT NULL CHECK (quantity > 0),
            created_at timestamptz NOT NULL DEFAULT now(),
            updated_at timestamptz NOT NULL DEFAULT now(),
            UNIQUE (order_id, product_id)
        );
        -- Supports release and commit by order.
        CREATE INDEX IF NOT EXISTS reservations_order_idx ON reservations(order_id);
        CREATE TABLE IF NOT EXISTS outbox (
            id uuid PRIMARY KEY,
            aggregate_id uuid NOT NULL,
            event_type text NOT NULL,
            payload jsonb NOT NULL,
            headers jsonb NOT NULL DEFAULT '{}'::jsonb,
            created_at timestamptz NOT NULL DEFAULT now(),
            updated_at timestamptz NOT NULL DEFAULT now(),
            published_at timestamptz
        );
        -- Supports the relay's unpublished scan.
        CREATE INDEX IF NOT EXISTS outbox_unpublished_idx ON outbox(created_at) WHERE published_at IS NULL;
    "#).execute(pool).await?;
    Ok(())
}

