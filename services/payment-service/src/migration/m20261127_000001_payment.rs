pub async fn up(pool: &sqlx::PgPool) -> Result<(), sqlx::Error> {
    sqlx::raw_sql(r#"
        CREATE TABLE IF NOT EXISTS payment_intents (
            id uuid PRIMARY KEY,
            order_id uuid NOT NULL UNIQUE,
            idempotency_key text NOT NULL UNIQUE,
            request_hash bytea NOT NULL,
            amount_minor bigint NOT NULL CHECK (amount_minor > 0),
            currency char(3) NOT NULL,
            status text NOT NULL CHECK (status IN ('pending','succeeded','failed')),
            provider_ref text,
            request_ref uuid UNIQUE,
            phone text,
            created_at timestamptz NOT NULL DEFAULT now(),
            updated_at timestamptz NOT NULL DEFAULT now()
        );
        ALTER TABLE payment_intents ADD COLUMN IF NOT EXISTS request_ref uuid UNIQUE;
        ALTER TABLE payment_intents ADD COLUMN IF NOT EXISTS phone text;
        CREATE TABLE IF NOT EXISTS refunds (
            id uuid PRIMARY KEY,
            payment_id uuid NOT NULL UNIQUE REFERENCES payment_intents(id),
            status text NOT NULL CHECK (status IN ('succeeded','failed')),
            created_at timestamptz NOT NULL DEFAULT now(),
            updated_at timestamptz NOT NULL DEFAULT now()
        );
        CREATE TABLE IF NOT EXISTS audit_log (
            id uuid PRIMARY KEY,
            payment_id uuid REFERENCES payment_intents(id),
            action text NOT NULL,
            created_at timestamptz NOT NULL DEFAULT now(),
            updated_at timestamptz NOT NULL DEFAULT now()
        );
        -- Supports payment audit history.
        CREATE INDEX IF NOT EXISTS audit_log_payment_idx ON audit_log(payment_id,created_at DESC);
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
        -- Supports relay scan of unpublished events.
        CREATE INDEX IF NOT EXISTS outbox_unpublished_idx ON outbox(created_at) WHERE published_at IS NULL;
    "#).execute(pool).await?;
    Ok(())
}
