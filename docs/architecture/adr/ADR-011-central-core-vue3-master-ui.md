# ADR-011: CBT Central Core Vue 3 is the Master Platform UI

- Status: accepted
- Date: 2026-12-05

## Context

The Master Platform needs an institutional administration UI for multi-college CBT operations. A dedicated Vue 3 dashboard already exists at `cbt-central-core-vue3` and has been refined for this product.

## Decision

Use **`cbt-central-core-vue3`** as the **Central System / Master Platform UI**.

- Path: `cbt-central-core-vue3/`
- Role: browser admin portal for colleges, centres, exams, results, sync, and settings
- Backend: Laravel Rust Master API at `master/backend-rust`
- The scaffold at `master/frontend` is superseded for product UI work; keep or later replace it with this app (or move this app into `master/frontend` when convenient)

## Consequences

+ Clear product UI for Master phases (04–08, 17–19)
+ Navigation IA matches Master responsibilities (see [central-core-ui.md](../../central-core-ui.md): Candidates, Registration, Exams, Academic structure)
− Wire this app to Laravel auth/API in later phases
− Avoid building a second competing Master dashboard
