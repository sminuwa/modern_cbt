# Phase 15-lite Implementation Notes

**Aligned:** 2026-12-10 · Camera-only attendance (no fingerprint hardware)

## Scope

Institutions without biometric scanners use the **workstation webcam** for attendance:

1. Candidate starts the paper.
2. Client requests the device camera (`getUserMedia`).
3. One still is captured and posted to Runtime.
4. Live mirrored preview stays under the question navigator for the rest of the sitting.
5. If the camera is missing or denied, the exam **continues**; attendance is recorded as `camera_status: unavailable`.

Fingerprint / QR / smart card / face matching remain deferred until hardware is available (tracked outside the V1 hall path).

## Status

**Phase 15-lite: done** for camera attendance. Full biometric hardware adapters are explicitly out of V1.

## Runtime

| Path | Purpose |
|---|---|
| `POST /v1/candidate/exams/{package_id}/attendance` | Roster-gated webcam check-in; optional JPEG/WebP base64 still |

- Stores evidence under `{centre_data_dir}/attendance/{package_id}/…`
- Reuses `attendance_records` (`method: webcam`)
- Soft-upserts when already checked in (updates camera evidence)
- Enqueues outbound attendance for Master push when online

## Candidate Client

- Sidebar **Attendance camera** strip below `.q-nav`
- Status chip: Starting / Capturing / Live / Unavailable
- Tauri command `record_attendance`
- macOS `NSCameraUsageDescription` via `src-tauri/Info.plist`

## Not in this slice

- Continuous video upload / Manager live view
- Periodic mid-exam snapshots
- Face verification
- Fingerprint SDK adapters
