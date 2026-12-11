# Master Laravel Rust — M3 Notes

Question bank parity (Phase 06): banks, topics, questions, review, versioning, candidate-safe projections.

## Delivered

- Migration `2026_12_06_030000`: `question_banks`, `question_topics`, `question_tags`, `questions`, `question_options`, `question_answers`, `question_tag`, `question_media`
- Models + relations (options, answer, tags, media, bank/topic/course)
- Support: `question_types`, `question_presenter` (admin vs candidate-safe), `question_service` (create / update / version fork)
- Routes:
  - `GET|POST /question-banks` (options=1 nested banks+topics)
  - `GET|POST /question-topics`
  - `GET|POST /questions`, `GET|PATCH /questions/{id}`, `POST .../review`, `GET .../versions`
- RBAC: `questions.create` (write), `questions.review` (review); keys only for create/review/platform admin
- Seed: FCT `CSC101-BANK` + INTRO topic + 3 demo questions (approved / draft / in_review)
- `/version` phase → `M3`
- Tests: review → version bump → candidate_safe hides keys

## Run

```bash
export PATH="$HOME/.laravel/bin:$PATH"
cd master/backend-rust
laravel migrate:fresh --seed
laravel serve --port=8001
```

## Gaps vs PHP (acceptable for M3 exit)

- CSV import/export
- Multipart media upload / destroy
- Bank/topic patch; full 300-question bulk seed
- In-memory pagination (fine for demo; DB paginate later)

## Next (M4)

Examinations + workflow + signed packages.
