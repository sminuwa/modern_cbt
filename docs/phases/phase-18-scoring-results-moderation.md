# Phase 18 – Scoring, Results & Moderation

**Stage E – EXAMINATION OPERATIONS**

> Status: `done` (V1)

---

**Objective:** Process examination submissions and return authoritative results to the Master Platform.

### Scoring Support

- Single-choice MCQ.
- Multiple-select.
- True/False.
- Fill-in-the-blank (exact accepted-list match today; fuzzy tolerance → [FF-001](../future-features.md)).
- Short-answer rules (same; fuzzy tolerance → [FF-001](../future-features.md)).
- Essay/manual marking.
- Partial marks.
- Negative marking.
- Section scoring.

### Result Workflow

```text
Candidate Submission
       |
       v
Centre Scoring Engine
       |
       v
Provisional Result
       |
       v
Centre Validation
       |
       v
Master Synchronization
       |
       v
Institutional Review
       |
       v
Approved Result
       |
       v
Result Publication
```

### Coding Agent Prompt

# PHASE 18 – SCORING, RESULTS AND MODERATION

Implement scoring and result processing.

## Question Scoring

Support:

- Single-choice MCQ.
- Multiple-select.
- True/False.
- Fill-in-the-blank (exact accepted-list match today; fuzzy tolerance → [FF-001](../future-features.md)).
- Short-answer rules (same; fuzzy tolerance → [FF-001](../future-features.md)).
- Essay/manual marking.
- Partial marks.
- Negative marking.
- Section-level scoring.

## Results

Generate:

- Raw score.
- Total marks.
- Percentage.
- Pass/fail status.
- Grade where configured.
- Question-level performance.
- Examination statistics.

## Result Integrity

Store:

- Examination attempt ID.
- Submission version.
- Question versions.
- Answer records.
- Scoring rule version.
- Scoring timestamp.
- Calculated result.

Submitted answers must remain immutable.

Corrections must be recorded as auditable amendments.

## Synchronization

Synchronize finalized results and required answer evidence to Master.

Implement retry-safe synchronization and reconciliation.

## Master Result Management

Allow authorized officers to:

- Review results.
- Moderate manual answers.
- Approve results.
- Publish results.
- Export results.
- Generate performance reports.

Create comprehensive scoring tests and ensure consistent scoring across supported question types.

## Phase Acceptance Criteria

- Automatic scoring works for supported objective question types.
- Manual marking is supported for subjective questions.
- Scoring versions are preserved.
- Submitted answers cannot be silently modified.
- Results synchronize and reconcile correctly.
- Institutional approval and publication work.
