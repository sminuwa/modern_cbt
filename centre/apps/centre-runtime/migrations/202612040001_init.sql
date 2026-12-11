-- Centre Runtime initial schema scaffold (Phase 02)
-- Business tables arrive in later phases; this proves SQLx migrations work.

CREATE EXTENSION IF NOT EXISTS "pgcrypto";

CREATE TABLE IF NOT EXISTS schema_meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO schema_meta (key, value)
VALUES ('phase', '02-infrastructure')
ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW();

CREATE TABLE IF NOT EXISTS centre_profile (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    centre_uuid UUID,
    name TEXT NOT NULL DEFAULT 'Local Centre',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
