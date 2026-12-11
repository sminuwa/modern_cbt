# Phase 05 Implementation Notes

**Aligned:** 2026-12-09 · Master = `master/backend-rust` · UI = `cbt-central-core-vue3`

## Delivered

- Academic structure (tenant-scoped): faculties, schools (API), departments, programmes, courses, sessions, semesters, levels
- Candidates: CRUD, search/filter, status, `candidate_type`, optional programme/department/level; CSV import/export
- **Registrations** API: modes `course` | `event` | `open`; single + bulk upsert; bulk by `candidate_ids` or **`candidate_numbers`**; statuses registered / dropped / deferred / withdrawn / cancelled / completed (UI uses registered + dropped on exam roster)
- Eligibility API from registrations + optional examination eligibility JSON
- RBAC: academic + candidates manage permissions for college roles
- Central Core UI:
  - **Candidates** — people registry (CRUD, CSV)
  - **Academic →** Faculties, Departments, Programmes, Courses, Sessions, Semesters, Levels
  - Exam-scoped roster: **Exams → Candidates** step (import by registration number) — primary registration UX today
- Standalone **Registration** sidebar item removed; `/registration` redirects to Exams. `RegistrationsView.vue` retained but not mounted

## Terminology

**Candidate** = anyone who may sit a CBT. Do not use “student” as the product noun. Enum value `student` means enrolled learner type.

## Key APIs

```
GET  /api/v1/colleges/{id}/academic
POST /api/v1/colleges/{id}/faculties|schools|departments|programmes|sessions|semesters|levels|courses
GET  /api/v1/colleges/{id}/candidates
POST /api/v1/colleges/{id}/candidates
POST /api/v1/colleges/{id}/candidates/import
GET  /api/v1/colleges/{id}/registrations
POST /api/v1/colleges/{id}/registrations
POST /api/v1/colleges/{id}/registrations/bulk
PATCH /api/v1/colleges/{id}/registrations/{id}
GET  /api/v1/colleges/{id}/eligibility?...
```

## CSV import columns

`candidate_number,first_name,last_name,email,phone,gender,status`

(Legacy headers `matric_number` / `matric` still accepted.)

## Run

```bash
cd master/backend-rust
laravel serve --host=127.0.0.1 --port=8001

cd cbt-central-core-vue3
npm run dev -- --port 5174
```

See [Central Core UI map](../central-core-ui.md).

## Known limitations

- Schools: API-ready; no dedicated Schools nav entity
- Lecturer–course assignments: client stubs / incomplete Master wiring — treat as deferred
- Eligibility JSON editor on exam settings still FF-020
- Global Registration page not mounted; use exam Candidates import for open-mode exam rosters
