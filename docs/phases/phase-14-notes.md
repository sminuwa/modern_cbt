# Phase 14 Implementation Notes

**Aligned:** 2026-12-09 · Candidate Client `client/` · Runtime public `/v1/candidate/*`

## Delivered

### Centre Runtime (public LAN)

| Path | Purpose |
|---|---|
| `POST /v1/candidate/login` | Auth with **candidate number + password** (V1 password = first name); soft-registers PC |
| `GET /v1/candidate/exams?candidate_number=` | Eligible open exams |
| `POST /v1/candidate/exams/{id}/start` | Start/resume session + candidate-safe paper |
| `POST /v1/candidate/exams/{id}/answers` | Durable answer drafts (idempotent `client_event_id`) |
| `POST /v1/candidate/exams/{id}/submit` | Persist submission, end session, enqueue outbound |

Also uses existing:

- `GET /v1/discovery`, `/v1/health`
- `POST /v1/workstations/register|heartbeat`
- `GET /v1/exams/active`

Migration: `candidate_answer_events` (`202612090002_candidate_answers.sql`). Paper served from verified sync package JSON with answer keys stripped.

### Candidate Client (`client/`)

- Renamed package/product to **candidate-client** (was student-client scaffold)
- Config persisted under local app data (`runtime_base_url`, join token, device id)
- UDP discovery (`CBT_DISCOVER?`) + manual Runtime URL
- Workstation register / heartbeat
- Candidate login → eligible exams → instructions → fullscreen exam shell
- Autosave + local answer queue with Runtime retry path
- Submit ends session; exit fullscreen

### Security (application-level)

- Fullscreen / undecorated / always-on-top exam mode via Tauri window APIs
- No admin token on candidate paths; join token only for workstation register
- Answer keys not exposed on candidate paper endpoint
- Production still requires Windows Assigned Access / app control (documented)

## Deferred to later phases

- Rich exam engine UX, timers UX polish → **Phase 16** (pool materialisation already live at publish/start)
- Fingerprint / full biometric stack → **Phase 15** (camera-only lite delivered — see [phase-15-notes.md](./phase-15-notes.md))
- Production Windows installers / MSI → Phase 21
- Certificate pinning / mTLS on LAN

## Run

```bash
# Runtime (allow LAN bind for real workstations)
HOST=0.0.0.0 PORT=9080 …

# Client
cd client && npm install && npm run tauri dev
```

## Tests

```bash
cargo check -p centre-runtime -p candidate-client
```
