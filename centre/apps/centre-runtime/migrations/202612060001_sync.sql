-- Phase 12 — Master↔Centre synchronization tables

CREATE TABLE IF NOT EXISTS sync_checkpoints (
    channel TEXT PRIMARY KEY,
    cursor_token TEXT NOT NULL,
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS sync_packages (
    package_id TEXT PRIMARY KEY,
    version TEXT NOT NULL,
    content_sha256 TEXT NOT NULL,
    path TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'verified',
    verified_at TEXT NOT NULL DEFAULT (datetime('now')),
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS sync_inbound_events (
    event_id TEXT PRIMARY KEY,
    entity_type TEXT NOT NULL,
    payload TEXT NOT NULL DEFAULT '{}',
    applied_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS sync_outbound_events (
    event_id TEXT PRIMARY KEY,
    entity_type TEXT NOT NULL,
    payload TEXT NOT NULL DEFAULT '{}',
    status TEXT NOT NULL DEFAULT 'pending',
    attempts INTEGER NOT NULL DEFAULT 0,
    next_retry_at TEXT,
    last_error TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS sync_outbound_due_idx
    ON sync_outbound_events (status, next_retry_at);

CREATE TABLE IF NOT EXISTS sync_audit (
    id INTEGER PRIMARY KEY,
    action TEXT NOT NULL,
    detail TEXT NOT NULL DEFAULT '{}',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

INSERT INTO schema_meta (key, value)
VALUES ('phase', '12-sync')
ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = datetime('now');
