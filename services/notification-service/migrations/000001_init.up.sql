CREATE TABLE IF NOT EXISTS deliveries (
 event_id uuid NOT NULL,
 event_type text NOT NULL,
 channel text NOT NULL,
 status text NOT NULL CHECK(status IN ('SENT','DEAD','SKIPPED')),
 attempt_count integer NOT NULL,
 payload jsonb NOT NULL,
 created_at timestamptz NOT NULL DEFAULT now(),
 updated_at timestamptz NOT NULL DEFAULT now(),
 PRIMARY KEY (event_id,channel)
);
ALTER TABLE deliveries DROP CONSTRAINT IF EXISTS deliveries_status_check;
ALTER TABLE deliveries ADD CONSTRAINT deliveries_status_check CHECK(status IN ('SENT','DEAD','SKIPPED'));
DO $$ BEGIN
 IF EXISTS (SELECT 1 FROM pg_constraint WHERE conname='deliveries_pkey' AND conrelid='deliveries'::regclass AND array_length(conkey,1)=1) THEN
  ALTER TABLE deliveries DROP CONSTRAINT deliveries_pkey;
  ALTER TABLE deliveries ADD PRIMARY KEY (event_id,channel);
 END IF;
END $$;
