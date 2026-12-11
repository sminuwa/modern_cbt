-- Centre-local feature flags editable from Centre Manager.
CREATE TABLE IF NOT EXISTS centre_settings (
    key TEXT PRIMARY KEY,
    value JSONB NOT NULL DEFAULT 'null'::jsonb,
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

INSERT INTO centre_settings (key, value)
VALUES ('attendance_camera_enabled', 'true'::jsonb)
ON CONFLICT (key) DO NOTHING;
