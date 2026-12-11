# Phase 06 Implementation Notes

**Aligned:** 2026-12-09 · Master = `master/backend-rust` · UI = `cbt-central-core-vue3`

## Delivered

- Multi-tenant question banks, topics, tags, options, answer payloads, and media tables
- Question types: single_choice, multiple_select, true_false, fill_blank, short_answer, essay, matching, ordering, image, mathematical
- Versioning: editing an approved latest question creates a new draft version (history preserved)
- Review workflow via `POST …/questions/{id}/review` (`draft` / `in_review` / `approved` / `retired`)
- Admin vs candidate-safe presenters — `?candidate_safe=1` omits `is_correct`, `answer`, and `explanation`
- CSV import/export for questions (spreadsheet-friendly; template download in UI)
- RBAC: `questions.create`, `questions.review`
- Central Core UI: Questions + Banks + Topics
- Feature tests: CRUD/review/versioning, key isolation, tenant isolation, type coverage

## Demo data (after migrate:fresh --seed)

| Item | Value |
|---|---|
| Bank | CSC101-BANK |
| Topics | INTRO, HW, SW, NET, DATA, SEC |
| Questions | **300** across all 10 types (`QuestionBankBulkSeeder`) |

Demo/seed via Laravel Rust seeders under `master/backend-rust/database/seeders` (not the removed PHP Master path).

## Key APIs

```
GET  /api/v1/colleges/{id}/question-banks
POST /api/v1/colleges/{id}/question-banks
POST /api/v1/colleges/{id}/question-topics
GET  /api/v1/colleges/{id}/questions
POST /api/v1/colleges/{id}/questions
GET  /api/v1/colleges/{id}/questions/{qid}
GET  /api/v1/colleges/{id}/questions/{qid}?candidate_safe=1
PATCH /api/v1/colleges/{id}/questions/{qid}
POST /api/v1/colleges/{id}/questions/{qid}/review
GET  /api/v1/colleges/{id}/questions/{qid}/versions
GET  /api/v1/colleges/{id}/questions/export
POST /api/v1/colleges/{id}/questions/import
```

## Run

```bash
cd master/backend-rust
laravel serve --host=127.0.0.1 --port=8001

cd cbt-central-core-vue3
npm run dev -- --port 5174
```

Use a seeded tenant, then open **Question Bank → Questions** / **Banks** / **Topics**.

## Known limitations

- Rich-text / math use HTML+LaTeX in stem fields; no dedicated WYSIWYG or KaTeX renderer yet (preview shows HTML)
- Media attachments: client stubs exist; Master media upload routes not fully wired in `routes/api.rs`
- `is_locked` used when questions are referenced by submitted/published exams; approved edits version instead of mutate in place
- Fuzzy / tolerant fill-blank marking → [FF-001](../future-features.md)
- Candidate-safe projection is opt-in query flag until examination runtime APIs exist
