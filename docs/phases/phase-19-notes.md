# Phase 19 Implementation Notes

> Status: **done** (V1 reporting / analytics)

## Shipped

### Master
- `GET /api/v1/colleges/{college}/reports/summary` — overall + group_by `exam|course|department|centre` (pass threshold default 40%)
- `GET /api/v1/colleges/{college}/reports/attendance` — centre-linked scored attempt counts
- `GET /api/v1/colleges/{college}/results/export` — CSV export (cap 20k rows)
- Auth: `results.view` + tenant college header

### Central Core
- **Analytics** — KPI cards + grouped table (replaces Coming soon)
- **Reports** — filtered result table + server CSV export

### Centre Manager
- **Reports** nav (was Activity log / soon) — attendance, PCs, sync history + local CSV export

## Deferred
- Question analytics (distractors, difficulty, response time)
- Lecturer activity reports
- Excel/PDF server exports (client table export remains for small sets)
- Dedicated `reports.view` permission (uses `results.view` for V1)
- Master Live Monitoring → shipped as Phase 17 follow-on (see phase-17-notes)

**Phase 19: done** for V1 Master analytics + Reports + Centre ops reports.
