-- Per-candidate attempt state for exam-day invigilator actions.

CREATE TABLE IF NOT EXISTS candidate_sessions (
    id TEXT PRIMARY KEY,
    package_id TEXT NOT NULL REFERENCES local_examinations(package_id) ON DELETE CASCADE,
    candidate_number TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'not_started',
    locked INTEGER NOT NULL DEFAULT 0,
    extra_minutes INTEGER NOT NULL DEFAULT 0,
    started_at TEXT,
    ended_at TEXT,
    last_action_at TEXT NOT NULL DEFAULT (datetime('now')),
    last_action TEXT,
    note TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE (package_id, candidate_number)
);

CREATE INDEX IF NOT EXISTS candidate_sessions_pkg_status_idx
    ON candidate_sessions (package_id, status);

INSERT INTO schema_meta (key, value)
VALUES ('phase', '13-candidate-sessions')
ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = datetime('now');
