# ADR-011: CBT Central Core Vue 3 is the Master Platform UI

- Status: accepted
- Date: 2026-12-05
- Updated: 2026-12-13 — app path moved to `master/frontend`

## Context

The Master Platform needs an institutional administration UI for multi-college CBT operations. The Vue 3 dashboard formerly at `cbt-central-core-vue3` is the product UI for this role.

## Decision

Use **`master/frontend`** as the **Central System / Master Platform UI**.

- Path: `master/frontend/`
- Role: browser admin portal for colleges, centres, exams, results, sync, and settings
- Backend: Laravel Rust Master API at `master/backend-rust`
- History: developed as `cbt-central-core-vue3`, then migrated into `master/frontend` so Master backend and UI share one tree. The old path retains only a redirect README.

## Consequences

+ Clear product UI for Master phases (04–08, 17–19)
+ Navigation IA matches Master responsibilities (see [central-core-ui.md](../../central-core-ui.md): Candidates, Registration, Exams, Academic structure)
+ Single canonical path under `master/`
− Wire this app to Laravel auth/API in later phases
− Avoid building a second competing Master dashboard
