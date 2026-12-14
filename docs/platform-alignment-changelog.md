# Platform ↔ Documentation Alignment Changelog

Tracks documentation updates that catch docs up to the live Central Core / Master platform.  
Product backlog items that are *not yet built* belong in [future-features.md](./future-features.md).

| Date | Change |
|---|---|
| 2026-12-14 | **Windows desktop CI:** `windows-desktop.yml` builds Centre Manager + Candidate Client NSIS/MSI on `windows-latest`. Notes: [windows-desktop-builds.md](./phases/windows-desktop-builds.md). |
| 2026-12-13 | **Public institution landing V1:** Master `/` + `/register`; `POST /api/v1/public/institution-applications` creates pending colleges; Colleges **Activate application**. Notes: [public-institution-landing-notes.md](./phases/public-institution-landing-notes.md). |
| 2026-12-13 | **Centre Backup V1:** Runtime ops-only backup/restore (excludes exam packages); Manager Backup tab. Notes: [centre-backup-notes.md](./phases/centre-backup-notes.md). |
| 2026-12-13 | **Master UI path:** migrated CBT Central Core from `cbt-central-core-vue3/` into canonical `master/frontend/`; old path is a redirect README. ADR-011 updated. |
| 2026-12-13 | **Desktop updates V1.1:** Tauri silent install (`silent_update_install` + process relaunch); Master/Runtime `/tauri` updater JSON; signing keys under `signing/`. Notes: [desktop-updates-notes.md](./phases/desktop-updates-notes.md). |
| 2026-12-13 | **Desktop updates V1:** Master `/desktop-updates/{app}` + Runtime proxy; Centre Manager & Candidate Client launch gate (soft/required, skip budget). Notes: [desktop-updates-notes.md](./phases/desktop-updates-notes.md). |
| 2026-12-12 | **Live Monitoring V1:** Master `/monitoring/overview|centres|activity` + Central Core Live Monitoring (poll). Hall incidents stay on Centre Manager. Notes: [phase-17-notes.md](./phases/phase-17-notes.md). |
| 2026-12-12 | **Phase 21-lite:** Master deploy guide + centre/candidate rollout outline; MSI packaging deferred. Notes: [phase-21-notes.md](./phases/phase-21-notes.md). |
| 2026-12-12 | **Phase 20-lite:** Security/QA checklist + `scripts/phase20-smoke.sh`. Full concurrent load farm deferred. Notes: [phase-20-notes.md](./phases/phase-20-notes.md). |
| 2026-12-12 | **Phase 19 V1:** Master reports/summary + results CSV export; Central Core Analytics/Reports; Centre Manager Reports tab. Notes: [phase-19-notes.md](./phases/phase-19-notes.md). |
| 2026-12-12 | **Phase 18 V1:** Master scores centre `submission` inbound events into `examination_results`; Results list/approve/publish in Central Core. Essay manual mark UI deferred. Notes: [phase-18-notes.md](./phases/phase-18-notes.md). |
| 2026-12-12 | **Phase 17 V1:** Centre Runtime `exam_incidents` + admin list/create/resolve; ops overview counters; Manager Incidents tab. Master Live Monitoring deferred. Notes: [phase-17-notes.md](./phases/phase-17-notes.md). |
| 2026-12-12 | **Phase 16 V1:** mark-for-review + palette, section cue, save status; submit/autosave carry `marked_for_review`. Notes: [phase-16-notes.md](./phases/phase-16-notes.md). |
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
