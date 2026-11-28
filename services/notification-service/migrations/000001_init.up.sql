CREATE TABLE IF NOT EXISTS deliveries (
 event_id uuid PRIMARY KEY,
 event_type text NOT NULL,
 channel text NOT NULL,
 status text NOT NULL CHECK(status IN ('SENT','DEAD')),
 attempt_count integer NOT NULL,
 payload jsonb NOT NULL,
 created_at timestamptz NOT NULL DEFAULT now(),
 updated_at timestamptz NOT NULL DEFAULT now()
);
