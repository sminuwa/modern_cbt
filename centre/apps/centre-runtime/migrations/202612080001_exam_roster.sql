-- Local copy of Master-registered candidates for downloaded exams.

CREATE TABLE IF NOT EXISTS local_exam_candidates (
    package_id TEXT NOT NULL REFERENCES local_examinations(package_id) ON DELETE CASCADE,
    candidate_number TEXT NOT NULL,
    candidate_name TEXT NOT NULL DEFAULT '',
    candidate_id TEXT,
    registration_id TEXT,
    registration_status TEXT NOT NULL DEFAULT 'registered',
    meta JSONB NOT NULL DEFAULT '{}'::jsonb,
    synced_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (package_id, candidate_number)
);

CREATE INDEX IF NOT EXISTS local_exam_candidates_pkg_idx
    ON local_exam_candidates (package_id, candidate_number);

INSERT INTO schema_meta (key, value)
VALUES ('phase', '13-roster')
ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = NOW();
