-- Phase 12 — Master↔Centre synchronization tables

CREATE TABLE IF NOT EXISTS sync_checkpoints (
    channel TEXT PRIMARY KEY,
    cursor_token TEXT NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS sync_packages (
    package_id TEXT PRIMARY KEY,
    version TEXT NOT NULL,
    content_sha256 TEXT NOT NULL,
    path TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'verified',
    verified_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS sync_inbound_events (
    event_id UUID PRIMARY KEY,
    entity_type TEXT NOT NULL,
    payload JSONB NOT NULL DEFAULT '{}'::jsonb,
    applied_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE TABLE IF NOT EXISTS sync_outbound_events (
    event_id UUID PRIMARY KEY,
    entity_type TEXT NOT NULL,
    payload JSONB NOT NULL DEFAULT '{}'::jsonb,
    status TEXT NOT NULL DEFAULT 'pending',
    attempts INT NOT NULL DEFAULT 0,
    next_retry_at TIMESTAMPTZ,
    last_error TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS sync_outbound_due_idx
    ON sync_outbound_events (status, next_retry_at);

CREATE TABLE IF NOT EXISTS sync_audit (
    id BIGSERIAL PRIMARY KEY,
    action TEXT NOT NULL,
    detail JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO schema_meta (key, value)
VALUES ('phase', '12-sync')
ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW();
