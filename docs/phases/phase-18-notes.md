# Phase 18 Implementation Notes

**Aligned:** 2026-12-12 · Master scoring + Results UI (V1)

## Delivered

- Master table `examination_results` (unique package + candidate) with provisional → approved → published workflow
- `scoring_service`: objective MCQ / true-false / multi-select, fill-blank & short-answer exact accepted-list match, essay/unknown → 0 + `needs_manual`, optional exam negative marking
- Centre sync `POST /centre-sync/events`: after storing inbound `submission` (or submitted `answers`), upsert provisional results from Master DB keys (ExaminationPackage → items + Question options/answers)
- Sanctum college APIs: list / show / approve / publish results; `POST …/examinations/{exam}/score-inbound` reprocess
- Vue **Results** view (filter by exam + status, approve/publish actions); removed from Coming soon

## Deferred

- Essay / subjective manual mark UI and partial credit editor
- Fuzzy fill-blank tolerance ([FF-001](../future-features.md))
- Pass/grade cut-offs (platform records scores only)
- Centre-side scoring engine / result push (Master is authoritative for V1)
- Analytics / Reports (Phase 19)
- Bulk export & institutional performance reports

## Status

**Phase 18: done** for V1 Master scoring + Results moderation.
