# Phase 13 Implementation Notes

**Aligned:** 2026-12-09 · Centre Runtime ops + Manager surfaces

## Delivered

### Database

- `local_examinations` — cached from verified sync packages (pull upserts; readiness often set `ready` on pull)
- `exam_roster` / candidate rows — replaced from Master package roster on pull
- `workstations` — device_id, IP, status, assigned exam, health
- `attendance_records` — unique per exam + candidate number
- `hardware_devices` — webcam / fingerprint / smart_card / qr_scanner registry

### Runtime APIs

Admin (AdminBearer + loopback):

| Path | Purpose |
|---|---|
| `GET /v1/admin/ops/overview` | Counts for Home |
| `GET /v1/admin/exams` | Local exams + readiness |
| `POST /v1/admin/exams/{id}/readiness` | Set ready / in_progress / closed |
| `GET /v1/admin/workstations` | Inventory |
| `POST /v1/admin/workstations/{id}/assign` | Assign exam |
| `GET /v1/admin/attendance` | Check-ins |
| `POST /v1/admin/attendance/check-in` | Manual check-in (409 if duplicate) |
| `GET/POST /v1/admin/hardware` | List / register |
| `POST /v1/admin/hardware/{id}/diagnose` | Status stamp (not real device probing) |
| Candidate roster + invigilator actions | List / end / restart / adjust / unlock / start helpers |

Public LAN:

| Path | Purpose |
|---|---|
| `POST /v1/workstations/register` | Join with `join_token` |
| `POST /v1/workstations/heartbeat` | Presence |
| `GET /v1/exams/active` | Ready exams for clients |
| `GET /v1/ws/ops` | Live events |

`WORKSTATION_JOIN_SECRET` defaults to `ADMIN_TOKEN`. Check-in enqueues outbound `attendance` for Phase 12 push. Schema marker `phase = '13-ops'`.

### Centre Manager (shipped UI)

- Overview / Home counts
- **Server & network** (Phase 11)
- **Exams** — sync + local exams + candidate roster / invigilator actions
- **Workstations** — live list + assign exam; WebSocket refresh
- **Hardware** — register + diagnose stamp

### Partial / API-ready but not fully wired in Manager UI

- Hall **Start / Close** readiness controls: Tauri command exists; not invoked from main App UI (pull often auto-sets `ready`)
- Attendance check-in form: Runtime API shipped; Manager page surface incomplete vs older notes

## Deferred

- Candidate client registration UI (Phase 14)
- Real biometric capture (Phase 15)
- Live question engine (Phase 16)
- Real hardware probing beyond status stamp

## Tests

```bash
cargo check -p centre-runtime -p centre-manager
# Smoke: register workstation, heartbeat, check-in duplicate → 409
```
