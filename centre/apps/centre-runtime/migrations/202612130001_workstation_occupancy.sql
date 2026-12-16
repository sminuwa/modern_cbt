-- Live occupancy on hall PCs: filled automatically when a candidate signs in / starts.
-- SQLite allows one ADD COLUMN per statement.

ALTER TABLE workstations ADD COLUMN current_candidate_number TEXT;
ALTER TABLE workstations ADD COLUMN current_candidate_name TEXT;
ALTER TABLE workstations ADD COLUMN current_package_id TEXT REFERENCES local_examinations(package_id) ON DELETE SET NULL;

CREATE INDEX IF NOT EXISTS workstations_current_pkg_idx
    ON workstations (current_package_id)
    WHERE current_package_id IS NOT NULL;

INSERT INTO schema_meta (key, value)
VALUES ('phase', '14-workstation-occupancy')
ON CONFLICT (key) DO UPDATE SET value = EXCLUDED.value, updated_at = datetime('now');
