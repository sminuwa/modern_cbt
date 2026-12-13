-- Phase 17 — examination incidents / centre monitoring

CREATE TABLE IF NOT EXISTS exam_incidents (
    id UUID PRIMARY KEY,
    package_id TEXT NOT NULL,
    candidate_number TEXT,
    workstation_id UUID,
    category TEXT NOT NULL,
    description TEXT,
    evidence_uri TEXT,
    recorded_by TEXT,
    status TEXT NOT NULL DEFAULT 'open',
    resolution_notes TEXT,
    resolved_by TEXT,
    resolved_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

CREATE INDEX IF NOT EXISTS exam_incidents_package_idx ON exam_incidents (package_id);
CREATE INDEX IF NOT EXISTS exam_incidents_status_idx ON exam_incidents (status);
CREATE INDEX IF NOT EXISTS exam_incidents_created_idx ON exam_incidents (created_at DESC);

INSERT INTO schema_meta (key, value)
VALUES ('phase', '17-monitoring')
ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW();
