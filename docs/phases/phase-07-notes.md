# Phase 07 Implementation Notes

**Aligned:** 2026-12-09 · Master = `master/backend-rust` · UI = `cbt-central-core-vue3`

## Delivered

- Examinations (tenant-scoped): create/configure via hub at `/exams/:id/{settings|centres|questions|pools|candidates|review}`
- Settings: purpose (academic / professional / promotional / other), title, academic links when academic, **starts_at / ends_at** (Flatpickr datetime; past dates allowed), duration, attempts, shuffle, instructions
- Venue step: college **home centre** (V1 one college ↔ one college-owned venue); auto-assign when missing
- Fixed question items + optional random pools; candidate-safe preview
- Candidates step: import by **registration numbers** → `POST …/registrations/bulk` (`mode: open`); roster DataTable with drop/restore
- Validation: title, duration, **start required**, end ≥ start, content completeness before publish/submit
- Direct workflow: **Publish** from exam header and Review (and list row actions); Approval mode: Submit for review / Resubmit
- List columns include status, **Pulls** (centre package acks), **Pushes** (inbound centre events)
- Immutable question version refs on items; submit/publish locks those versions
- Feature coverage in Master API tests; demo seed creates exams across workflow statuses

## Key APIs

```
GET    /api/v1/colleges/{id}/examinations
POST   /api/v1/colleges/{id}/examinations
GET    /api/v1/colleges/{id}/examinations/{exam}
PATCH  /api/v1/colleges/{id}/examinations/{exam}
DELETE /api/v1/colleges/{id}/examinations/{exam}
POST   /api/v1/colleges/{id}/examinations/{exam}/items
DELETE /api/v1/colleges/{id}/examinations/{exam}/items/{item}
POST   /api/v1/colleges/{id}/examinations/{exam}/pools
DELETE /api/v1/colleges/{id}/examinations/{exam}/pools/{pool}
GET    /api/v1/colleges/{id}/examinations/{exam}/preview
POST   /api/v1/colleges/{id}/examinations/{exam}/submit
POST   /api/v1/colleges/{id}/examinations/{exam}/assign-centres
POST   /api/v1/colleges/{id}/registrations/bulk   # exam roster by candidate_numbers
```

Publish / unpublish / packages → [phase-08-notes.md](./phase-08-notes.md).

## Statuses (authoring)

| Status | Editable | Notes |
|---|---|---|
| draft | yes | Authoring |
| returned | yes | After officer return (approval mode) |
| submitted / in_review / approved | no | Locked pending workflow |
| published | no | Unpublish returns to draft (Phase 08) |

## Run

```bash
cd master/backend-rust
# laravel serve --host=127.0.0.1 --port=8001

cd cbt-central-core-vue3
npm run dev -- --host 0.0.0.0 --port 5174
```

Open **Examinations → Exams**. Deep link example: `/exams/{id}/settings`.

See [Central Core UI map](../central-core-ui.md).

## Known limitations / deferred

- Pool materialisation at delivery/runtime (Phase 16), not on draft
- Explicit save (no background autosave debounce)
- Eligibility JSON editor on exam UI still open (FF-020); roster is number-import based
- Dedicated sections CRUD UI is simplified (default section + items/pools)
- Standalone global **Registration** nav removed — roster lives on the exam Candidates step (`RegistrationsView.vue` retained but unwired)
