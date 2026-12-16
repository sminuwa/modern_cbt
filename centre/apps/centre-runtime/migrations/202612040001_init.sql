-- Centre Runtime initial schema scaffold (Phase 02)
-- Business tables arrive in later phases; this proves SQLx migrations work.

CREATE TABLE IF NOT EXISTS schema_meta (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

INSERT INTO schema_meta (key, value)
VALUES ('phase', '02-infrastructure')
ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = datetime('now');

CREATE TABLE IF NOT EXISTS centre_profile (
    id TEXT PRIMARY KEY,
    centre_uuid TEXT,
    name TEXT NOT NULL DEFAULT 'Local Centre',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);
