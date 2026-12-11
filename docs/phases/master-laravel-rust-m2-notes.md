# Master Laravel Rust — M2 Notes

Academic structure + candidates + registrations + eligibility (Phase 05 parity).

## Delivered

- Migration `2026_12_06_020000`: faculties, schools, programmes, sessions, semesters, levels, candidates, enrolments, registrations, lecturer assignments; alters departments/courses
- Models: Faculty, School, Department, Programme, AcademicSession, Semester, AcademicLevel, Course, Candidate, Registration
- `GET /colleges/{college}/academic` overview
- Store: faculties, schools, departments, programmes, sessions, semesters, levels, courses (`academic.manage`)
- Candidates list/show/store (`candidates.manage` on write)
- Registrations list/store/bulk — modes `course` | `event` | `open`
- Eligibility list by mode/filters (active candidates with `registered` rows)
- Seed: FCT SET/CSC academic demo + Ada/Alan candidates with CSC101 course registrations
- `/version` phase → `M2`
- Tests: academic → candidates → bulk registrations → eligibility (course + event)

## Run

```bash
export PATH="$HOME/.laravel/bin:$PATH"
cd master/backend-rust
laravel migrate:fresh --seed
laravel serve --port=8001
```

Login: `admin@cbt.local` / `password` — academic overview and eligibility should return seeded FCT data.

## Gaps vs PHP (acceptable for M2 exit)

- Candidate CSV import, patch update
- Registration patch; lecturer-assignment APIs
- Academic entity list/`{entity}` pagination + patch updates
- Examination-derived eligibility (needs M4 exams)

## Next (M3)

Question bank / topics / questions CRUD + review workflow.
