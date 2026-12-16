-- Phase 13 — examination ops, workstations, attendance, hardware

CREATE TABLE IF NOT EXISTS local_examinations (
    package_id TEXT PRIMARY KEY REFERENCES sync_packages(package_id) ON DELETE CASCADE,
    title TEXT NOT NULL DEFAULT 'Examination',
    version TEXT NOT NULL DEFAULT '1.0.0',
    schedule TEXT NOT NULL DEFAULT '{}',
    readiness TEXT NOT NULL DEFAULT 'blocked',
    status TEXT NOT NULL DEFAULT 'ready',
    content_sha256 TEXT NOT NULL DEFAULT '',
    updated_at TEXT NOT NULL DEFAULT (datetime('now')),
    created_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE IF NOT EXISTS workstations (
    id TEXT PRIMARY KEY,
    device_id TEXT NOT NULL UNIQUE,
    display_name TEXT NOT NULL DEFAULT 'Workstation',
    ip TEXT,
    client_version TEXT,
    status TEXT NOT NULL DEFAULT 'offline',
    last_seen_at TEXT,
    assigned_exam_id TEXT REFERENCES local_examinations(package_id) ON DELETE SET NULL,
    health TEXT NOT NULL DEFAULT '{}',
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS workstations_status_idx ON workstations (status);

CREATE TABLE IF NOT EXISTS attendance_records (
    id TEXT PRIMARY KEY,
    exam_id TEXT NOT NULL REFERENCES local_examinations(package_id) ON DELETE CASCADE,
    candidate_number TEXT NOT NULL,
    candidate_name TEXT NOT NULL DEFAULT '',
    checked_in_at TEXT NOT NULL DEFAULT (datetime('now')),
    method TEXT NOT NULL DEFAULT 'manual',
    camera_status TEXT NOT NULL DEFAULT 'not_checked',
    fingerprint_status TEXT NOT NULL DEFAULT 'not_checked',
    evidence_uri TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    UNIQUE (exam_id, candidate_number)
);

CREATE INDEX IF NOT EXISTS attendance_exam_idx ON attendance_records (exam_id, checked_in_at DESC);

CREATE TABLE IF NOT EXISTS hardware_devices (
    id TEXT PRIMARY KEY,
    workstation_id TEXT REFERENCES workstations(id) ON DELETE SET NULL,
    kind TEXT NOT NULL,
    manufacturer TEXT,
    model TEXT,
    driver_version TEXT,
    status TEXT NOT NULL DEFAULT 'unknown',
    last_checked_at TEXT,
    created_at TEXT NOT NULL DEFAULT (datetime('now')),
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE INDEX IF NOT EXISTS hardware_kind_idx ON hardware_devices (kind);

INSERT INTO schema_meta (key, value)
VALUES ('phase', '13-ops')
ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = datetime('now');
