-- Per-candidate attempt state for exam-day invigilator actions.

CREATE TABLE IF NOT EXISTS candidate_sessions (
    id UUID PRIMARY KEY,
    package_id TEXT NOT NULL REFERENCES local_examinations(package_id) ON DELETE CASCADE,
    candidate_number TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'not_started',
    locked BOOLEAN NOT NULL DEFAULT FALSE,
    extra_minutes INT NOT NULL DEFAULT 0,
    started_at TIMESTAMPTZ,
    ended_at TIMESTAMPTZ,
    last_action_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    last_action TEXT,
    note TEXT,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    UNIQUE (package_id, candidate_number)
);

CREATE INDEX IF NOT EXISTS candidate_sessions_pkg_status_idx
    ON candidate_sessions (package_id, status);

INSERT INTO schema_meta (key, value)
VALUES ('phase', '13-candidate-sessions')
ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW();
