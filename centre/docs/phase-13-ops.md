# Phase 13 — Centre exam operations

## Workstation join

Student software (or a lab script) posts:

```http
POST /v1/workstations/register
{ "join_token": "<WORKSTATION_JOIN_SECRET>", "device_id": "pc-01", "display_name": "Hall A-01", "ip": "192.168.10.101" }
```

Heartbeat the same way on `/v1/workstations/heartbeat`. Manager watches `/v1/ws/ops`.

## Attendance

Check-in is local-only and works offline via Runtime `POST /v1/admin/attendance/check-in`. Duplicates for the same exam + candidate number return HTTP 409. When Master is reachable, **Exams sync → Send results** flushes queued attendance events. Manager attendance form UI is still incomplete relative to the API.

## Exam readiness

After packages are pulled, local exams appear under Manager **Exams** (often auto-`ready` on pull). Runtime supports `POST /v1/admin/exams/{id}/readiness` for `ready` / `in_progress` / `closed`. Dedicated Start hall / Close controls in Manager UI are not fully wired yet.
