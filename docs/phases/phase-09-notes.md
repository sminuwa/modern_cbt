# Phase 09 Implementation Notes

**Aligned:** 2026-12-09 · Master = `master/backend-rust` · UI = `cbt-central-core-vue3`

## Delivered

- Examination centres: college-owned home venues + commercial centre model (API)
- **V1 product rule:** one college ⇒ **one college-owned home centre** (exam venue)
- Creating a college auto-provisions home centre + primary runtime server credentials (one-time secret modal)
- `POST /colleges/{id}/provision-exam-venue` when venue missing
- College authorizations (`centre_college`) for commercial multi-tenant use
- Centre Runtime servers: register, activate, revoke, heartbeat (client credentials for Phase 12 sync)
- Lifecycle: pending → approved → active / suspended; `centre_status_events`
- Exam assignment uses real centre IDs (home venue auto-selected on exams)
- Central Core UI: **Institutions → Colleges** (platform admin) — college detail hosts:
  - Home venue status + approve / activate / suspend / provision
  - **Runtime servers** DataTable (activate / revoke / credentials)
- Standalone **Examination Centres** / **Centre Servers** nav removed; `/examination-centres` and `/centre-servers` redirect to Colleges. `CentresView.vue` / `CentreServersView.vue` retained but unwired

## Key APIs

```
GET/POST  /api/v1/centres
GET       /api/v1/centres/{id}
POST      /api/v1/centres/{id}/approve|activate|suspend
POST      /api/v1/centres/{id}/authorize-college
DELETE    /api/v1/centres/{id}/colleges/{college}
POST      /api/v1/centres/{id}/servers
POST      /api/v1/centres/{id}/servers/{server}/activate|revoke|heartbeat
GET       /api/v1/centre-servers
GET       /api/v1/colleges/{id}/centres
POST      /api/v1/colleges/{id}/provision-exam-venue
```

## Run

```bash
cd master/backend-rust
laravel serve --host=127.0.0.1 --port=8001
```

Open **Institutions → Colleges** (platform admin) → college detail for venue + servers.

## Known limitations

- Commercial multi-college centre UX is API-first; college detail focuses on 1:1 home venue
- Full public centre marketplace / multi-venue per college is out of V1 scope
