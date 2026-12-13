-- Centre Manager toggle: force fullscreen/kiosk chrome during candidate exams.
INSERT INTO centre_settings (key, value)
VALUES ('exam_fullscreen_enabled', 'true'::jsonb)
ON CONFLICT (key) DO NOTHING;
