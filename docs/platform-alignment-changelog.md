# Platform ↔ Documentation Alignment Changelog

Tracks documentation updates that catch docs up to the live Central Core / Master platform.  
Product backlog items that are *not yet built* belong in [future-features.md](./future-features.md).

| Date | Change |
|---|---|
| 2026-12-10 | **Phase 15-lite:** device webcam attendance — live strip under question nav; start-of-exam still → `POST /v1/candidate/exams/{id}/attendance`; fingerprint deferred. Notes: [phase-15-notes.md](./phases/phase-15-notes.md). |
| 2026-12-09 | **Phase 14 started:** Candidate Client app (`client/`) + Runtime `/v1/candidate/*` login/start/answers/submit; discovery, workstation register, fullscreen shell, local answer queue. Notes: [phase-14-notes.md](./phases/phase-14-notes.md). |
| 2026-12-09 | Re-aligned Phase **05 / 07 / 08 / 09 / 12 / 13** notes + [central-core-ui.md](./central-core-ui.md) to shipped Master/Vue/Runtime/Manager: exam hub (schedule Flatpickr, venue 1:1, roster import, publish/unpublish header), packages on Exams (nav removed), Colleges as venue/servers hub, centre-sync download-day + roster + pull_count, Manager sync/ops honesty. **No product code changes.** |
| 2026-12-06 | **M6** Cutover: Central Core → Rust Master; PHP Master pathfinder removed from the repo. |
| 2026-12-06 | **M5** Laravel Rust Master centres: lifecycle, college authorize, servers/heartbeat. |
| 2026-12-06 | **M1** Laravel Rust Master RBAC: memberships, roles/permissions, audit, enriched `/auth/me`. |
| 2026-12-06 | **M0** Laravel Rust Master scaffold at `master/backend-rust` (health, Sanctum login, colleges, tenant header). |
| 2026-12-06 | Clarified Master target stack: **Laravel Rust** (not PHP). ADR-002 amended; PHP `master/backend` documented as pathfinder pending port. |
| 2026-12-06 | Phase 10 Centre Runtime/Manager architecture landed; see [phase-10-notes.md](./phases/phase-10-notes.md). |
| 2026-12-06 | Added [central-core-ui.md](./central-core-ui.md) as the canonical nav, terminology, and Registration model map. |
| 2026-12-06 | Renamed product language in phase notes: **Candidates** (not Students), **Exams** (not Examination List), **Registration** (generalized from course registration). |
| 2026-12-06 | Documented Candidates menu split from Academic; Academic = structure only (Faculties, Departments, Programmes, Courses, Sessions, Levels). |
| 2026-12-06 | Documented nav order: Examinations → Question Bank → Academic; Users & Access between Sync and Settings. |
| 2026-12-06 | Documented Registration modes `course` \| `event` \| `open`; eligibility as API/read model, not a separate roster page. |
| 2026-12-06 | Updated UI standards for Select2 / control parity and azure page-heading mark. |
| 2026-12-06 | Linked README / docs index / Phase 05–09 notes to the UI map and this changelog. |
