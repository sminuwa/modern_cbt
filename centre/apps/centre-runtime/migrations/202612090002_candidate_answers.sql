-- Local durable answer drafts + submissions for Candidate Client (Phase 14).

CREATE TABLE IF NOT EXISTS candidate_answer_events (
    id TEXT PRIMARY KEY,
    package_id TEXT NOT NULL REFERENCES local_examinations(package_id) ON DELETE CASCADE,
    candidate_number TEXT NOT NULL,
    event_kind TEXT NOT NULL DEFAULT 'answers', -- answers | submit
    client_event_id TEXT,
    payload TEXT NOT NULL DEFAULT '{}',
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE UNIQUE INDEX IF NOT EXISTS candidate_answer_events_idempotent_idx
    ON candidate_answer_events (package_id, candidate_number, client_event_id)
    WHERE client_event_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS candidate_answer_events_pkg_cand_idx
    ON candidate_answer_events (package_id, candidate_number, created_at DESC);

INSERT INTO schema_meta (key, value)
VALUES ('phase', '14-candidate-client')
ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = datetime('now');
