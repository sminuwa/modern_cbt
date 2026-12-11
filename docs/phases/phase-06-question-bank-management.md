# Phase 06 – Question Bank Management

**Stage B – MASTER PLATFORM**

> Status: `done`

---

**Objective:** Build a reusable institutional question bank.

### Supported Question Types

- Single-choice MCQ.
- Multiple-select MCQ.
- True/False.
- Fill-in-the-blank.
- Short answer.
- Essay.
- Matching.
- Ordering.
- Image-based.
- Mathematical questions.

### Additional Features

- Question categories.
- Topics.
- Difficulty levels.
- Question tags.
- Question import/export.
- Bulk creation.
- Question versioning.
- Question review.
- Rich-text editing.
- Image attachments.
- Mathematical expressions.

### Coding Agent Prompt

# PHASE 06 – QUESTION BANK MANAGEMENT

Implement a comprehensive multi-tenant question bank.

Questions must belong to a college and be organized by faculty, department, course and topic.

Support:

- Single-choice MCQ.
- Multiple-select MCQ.
- True/False.
- Fill-in-the-blank.
- Short answer.
- Essay.
- Matching.
- Ordering.
- Image-based questions.
- Mathematical questions.

Every question must support:

- Question content.
- Type.
- Marks.
- Difficulty.
- Topic.
- Tags.
- Options.
- Correct answers.
- Explanation.
- Attachments.
- Author.
- Review status.
- Version.

Build a Vue 3 question editor supporting rich text, mathematical expressions, images and previews.

Implement bulk imports and exports.

Maintain historical question versions.

Never expose correct answers through candidate-facing endpoints.

Ensure questions already referenced by published examinations cannot be destructively modified.

Deliver APIs, database migrations, interfaces, tests and documentation.

## Phase Acceptance Criteria

- All agreed question types can be created and edited.
- Rich-text and mathematical content render correctly.
- Question import and export work.
- Question version history is preserved.
- Correct answers are inaccessible through candidate-facing APIs.
