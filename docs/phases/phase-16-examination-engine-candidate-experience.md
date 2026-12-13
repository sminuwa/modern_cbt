# Phase 16 – Examination Engine & Candidate Experience

**Stage D – CANDIDATE DESKTOP CLIENT**

> Status: `done` (V1 engine + mark-for-review; see [phase-16-notes.md](./phase-16-notes.md))

---

**Objective:** Build the complete examination-taking experience.

### Interface

- Examination instructions.
- Countdown timer.
- Question navigation.
- Previous/next.
- Answer selection.
- Mark for review.
- Question palette.
- Section navigation.
- Progress indicator.
- Automatic saving.
- Submission confirmation.
- Automatic submission at expiry.

### Reliability

- Durable answer persistence.
- Answer revision tracking.
- Idempotent submissions.
- Server-controlled expiry.
- Session recovery.
- Local retry queue.
- Submission acknowledgements.

### Coding Agent Prompt

# PHASE 16 – EXAMINATION ENGINE AND CANDIDATE EXPERIENCE

Implement the complete CBT examination interface.

## User Interface

Create:

- Examination instruction screen.
- Examination start screen.
- Countdown timer.
- Question display.
- Answer selection.
- Previous and next controls.
- Question navigation palette.
- Mark-for-review functionality.
- Section navigation.
- Progress indicators.
- Submission confirmation.

Support every question type defined by the Master question bank.

Include image and mathematical question rendering.

## Execution Engine

Implement:

- Unique attempt IDs.
- Randomized question ordering.
- Randomized option ordering.
- Configurable sections.
- Marks allocation.
- Negative marking.
- Answer revision tracking.
- Automatic answer saving.
- Manual submission.
- Automatic submission at expiry.
- Session recovery.

## Data Integrity

Persist answer changes durably at Centre Runtime and maintain a local retry queue.

Display saved, pending and failed submission states clearly.

The Centre Runtime is authoritative for examination timing and attempt status.

Never allow the Candidate Client to independently extend an examination deadline.

## Reliability Testing

Test:

- Rapid question navigation.
- Client crashes.
- Network interruptions.
- Centre Runtime reconnection.
- Duplicate answer submissions.
- Examination expiry.
- Simultaneous submissions.

Deliver a fully functioning examination engine, not just a visual interface.

## Phase Acceptance Criteria

- Supported question types render correctly.
- Answers are persisted durably.
- Server-controlled timing works.
- Recovery after temporary network failure works.
- Duplicate requests do not corrupt answers.
- Manual and automatic submission work.

---

# STAGE E – EXAMINATION OPERATIONS
