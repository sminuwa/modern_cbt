-- Centre-local feature flags editable from Centre Manager.
CREATE TABLE IF NOT EXISTS centre_settings (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL DEFAULT 'null',
    updated_at TEXT NOT NULL DEFAULT (datetime('now'))
);

INSERT INTO centre_settings (key, value)
VALUES ('attendance_camera_enabled', 'true')
ON CONFLICT (key) DO NOTHING;
