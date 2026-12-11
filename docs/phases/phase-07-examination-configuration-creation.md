# Phase 07 – Examination Configuration & Creation

**Stage B – MASTER PLATFORM**

> Status: `done`  
> Implementation notes (authoritative for shipped behaviour): [phase-07-notes.md](./phase-07-notes.md) · UI map: [central-core-ui.md](../central-core-ui.md)

---

**Objective:** Allow lecturers to assemble examinations from their question banks.

**UI:** Central Core **Examinations → Exams** (configure hub: settings / venue / questions / pools / candidates / review).

### Scope

- Examination title.
- Course.
- Academic session.
- Semester.
- Duration.
- Start and end dates.
- Total marks.
- Pass marks.
- Negative marking.
- Question selection.
- Question pools.
- Sections.
- Randomization.
- Candidate eligibility.
- Centre assignment.
- Examination instructions.

### Coding Agent Prompt

# PHASE 07 – EXAMINATION CONFIGURATION AND CREATION

Implement examination creation for lecturers.

Allow lecturers to select questions from authorized question banks.

## Examination Settings

- Title and description.
- Course and academic session.
- Semester.
- Examination instructions.
- Duration.
- Start and end dates.
- Total marks.
- Pass marks.
- Negative marking.
- Attempt limits.
- Examination sections.
- Eligible candidate groups.
- Assigned centres.

## Question Selection

Support:

- Individual question selection.
- Topic-based selection.
- Difficulty-based selection.
- Multiple question banks.
- Random question pools.
- Question count configuration.
- Marks allocation.
- Randomized question ordering.
- Randomized answer options.

Validate total marks and examination configuration.

Provide a realistic candidate examination preview.

Maintain immutable references to the selected question versions.

Create examination drafts and autosave functionality.

Do not allow lecturers to publish examinations unless their permissions and institutional workflow permit it.

Deliver complete backend, frontend, migrations, tests and documentation.

## Phase Acceptance Criteria

- Lecturers can create and save examination drafts.
- Questions can be selected from authorized banks.
- Marks and duration validations work.
- Randomization settings can be configured.
- Examination preview matches the configured candidate experience.
- Published-question version references are preserved.
