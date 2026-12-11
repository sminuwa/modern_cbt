# Phase 08 Implementation Notes

**Aligned:** 2026-12-09 · Master = `master/backend-rust` · UI = `cbt-central-core-vue3`

## Phase 07 carry-in

- Exam drafts, items, pools, preview, venue, schedule, roster import — see [phase-07-notes.md](./phase-07-notes.md)
- Carry-overs: pool materialisation (Phase 16); eligibility UI (FF-020)

## Delivered (Phase 08)

- College workflow mode: `approval` | `direct` (+ optional `departmental` flag in settings) via `GET/PATCH …/examination-workflow`
- **General Settings** toggles direct vs approval; **Approval Queue** nav hidden in direct mode
- Officer path: start review → return (reason) / approve → publish
- Direct path: publish from **Exams** (header, Review, list actions) with `{ direct: true }` (draft auto-submits then packages)
- Publish creates **immutable signed package** (Ed25519 + content SHA-256); status `ready` for centre feed
- Manual **Mark distributed** on package (`POST …/examination-packages/{id}/distribute`)
- **Unpublish** (`POST …/examinations/{id}/unpublish`): requires `exams.publish` (platform admin bypasses RBAC); exam → `draft`; packages → `withdrawn` (leave centre download feed). Centres that already pulled keep local copies
- Append-only `examination_workflow_events`
- Package UX folded into **Exams** (View package / Mark distributed / Unpublish) — standalone **Exam Packages** nav removed (`ExamPackagesView.vue` retained; `/exam-packages` redirects to Exams)
- Exams list shows centre **Pulls** (ack `pull_count`) and **Pushes** (inbound sync events)

## Key APIs

```
GET  /api/v1/colleges/{id}/examination-workflow
PATCH /api/v1/colleges/{id}/examination-workflow
GET  /api/v1/colleges/{id}/examination-queue
POST /api/v1/colleges/{id}/examinations/{id}/start-review
POST /api/v1/colleges/{id}/examinations/{id}/return
POST /api/v1/colleges/{id}/examinations/{id}/approve
POST /api/v1/colleges/{id}/examinations/{id}/publish
POST /api/v1/colleges/{id}/examinations/{id}/unpublish
POST /api/v1/colleges/{id}/examinations/{id}/assign-centres
GET  /api/v1/colleges/{id}/examinations/{id}/workflow-events
GET  /api/v1/colleges/{id}/examination-packages
GET  /api/v1/colleges/{id}/examination-packages/{id}
POST /api/v1/colleges/{id}/examination-packages/{id}/distribute
```

Centre download / ack of ready packages → [phase-12-notes.md](./phase-12-notes.md).

## Workflow states in use

`draft` → (`submitted` → `in_review` → `returned` | `approved`) → `published`  
Package statuses: `ready` | `distributed` | `withdrawn`

Later lifecycle labels (scheduled / in progress / completed / archived) remain product roadmap beyond this phase.

## Run

```bash
cd master/backend-rust
laravel serve --host=127.0.0.1 --port=8001

cd cbt-central-core-vue3
npm run dev -- --port 5174
```

**Examinations → Exams** (and **Approval Queue** when mode = approval). Workflow: **System Settings → General Settings**.

## Known limitations

- Departmental multi-step approval UI is settings-flagged, not a full separate queue UX
- Unpublish does not revoke already-downloaded centre copies
- Results processing UI still Phase 18 / coming soon
