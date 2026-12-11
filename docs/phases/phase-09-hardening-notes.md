# Pre–Phase 10 Hardening Notes

Improvements applied after Phase 09, before Centre Runtime work.

## Security / correctness

- Question list/show returns marking keys only for `questions.create` / `questions.review` (or platform admin); others get candidate-safe projections.
- `X-College-Id` must match route `{college}` when both are present (422 on mismatch).
- Exam `assigned_centres` resolve real Phase 09 centre IDs; package manifest fills `assigned_centre_ids`.
- Departmental workflow: approve only after `in_review` (start-review required).

## Product / UX

- Candidates paginated; `candidate_type` (student|staff|applicant|external); import success notice styling.
- **Registration** generalized beyond course-only: modes `course` | `event` | `open`; dedicated **Candidates → Registration** page (bulk register, filters, drop/block/restore).
- Centres / approval queue / packages paginated; centre filters hit the API.
- Examinations: multi-select registered centres; question picker search + paging; nav label **Exams** (was Examination List).
- Approval queue: server search, departmental note, approve notes field.
- Dashboard live counts; KPI labels one word; Examination activity period switch (This Session = 12 months); unimplemented nav shows Coming soon.
- Packages: confirm distribute; show assigned centres.
- Select2 (`v-select2`) on selects, styled to match `.control`; placeholders on inputs/textareas; tighter page titles and question editor padding.
- Nav order: Examinations above Question Bank; Academic below Question Bank; Users & Access between Sync and Settings; Candidates factored out of Academic.

## Contracts

- `master-v1.yaml` sketch paths for candidates/examinations/registrations; schemas use `candidate_safe`.

## Docs

- Canonical UI map: [central-core-ui.md](../central-core-ui.md)
- Alignment log: [platform-alignment-changelog.md](../platform-alignment-changelog.md)
