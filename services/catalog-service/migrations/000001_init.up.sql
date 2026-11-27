CREATE TABLE IF NOT EXISTS categories (
    id uuid PRIMARY KEY,
    name text NOT NULL UNIQUE,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE IF NOT EXISTS products (
    id uuid PRIMARY KEY,
    category_id uuid NOT NULL REFERENCES categories(id),
    name text NOT NULL,
    description text NOT NULL DEFAULT '',
    price_minor bigint NOT NULL CHECK (price_minor >= 0),
    currency char(3) NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

-- Cursor pagination ordered by UUIDv7.
CREATE INDEX IF NOT EXISTS products_id_idx ON products(id);
-- Category-filtered lists.
CREATE INDEX IF NOT EXISTS products_category_id_idx ON products(category_id, id);
-- Case-insensitive name search.
CREATE INDEX IF NOT EXISTS products_name_lower_idx ON products(lower(name));

