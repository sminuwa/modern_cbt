# Centre Backup V1 (operational)

> Status: **done** (ops-only; exam packages excluded by design)

## Scope

Centre Runtime stores backups under `{centre_data_dir}/backups/{id}/`.

**Included**

- Allowlisted Postgres tables (sync metadata, local exams/roster stubs, sessions, answers, attendance, incidents, workstations, hardware, centre settings/profile)
- Attendance photo files under `attendance/`
- `network_plan.json` when present

**Excluded (malpractice / paper integrity)**

- `sync/packages/*.json` examination packages (question banks)
- Inbound `examination_package` event payloads (filtered on dump)

After restore, package rows are marked `needs_pull` when the paper file is missing. Operators must **re-download examinations from Cloud**.

## Safety

- Create and restore refuse while any candidates are still writing
- Restore requires `confirm: true`
- Backup ids are validated (no path traversal)
- Restore refuses manifests that claim to include exam packages

## APIs (admin bearer)

| Method | Path | Purpose |
|---|---|---|
| GET | `/v1/admin/backup/status` | Count, last backup, policy blurb |
| GET | `/v1/admin/backup` | List manifests |
| POST | `/v1/admin/backup` | Create (`{ notes? }`) |
| DELETE | `/v1/admin/backup/{id}` | Delete folder |
| POST | `/v1/admin/backup/{id}/restore` | Restore (`{ confirm: true }`) |

## Manager

Backup nav tab: create / list / restore / delete via Tauri commands `backup_*`.
