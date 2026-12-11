# Phase 05 – Academic Structure & Candidate Management

**Stage B – MASTER PLATFORM**

> Status: `done`

---

**Objective:** Build the academic records and candidate eligibility foundation.

**Terminology:** The people registry is **Candidate** (covers enrolled learners, staff promotional exams, and other sitters). Academic fields are optional.

### Scope

- Faculties.
- Schools.
- Departments.
- Programmes.
- Courses.
- Sessions.
- Semesters.
- Levels.
- Candidate registry (`candidate_number`, optional academic links).
- **Registration** (modes: `course` | `event` | `open`) — who may sit.
- Bulk imports.
- Lecturer-course assignment.

### Coding Agent Prompt

# PHASE 05 – ACADEMIC STRUCTURE AND CANDIDATE MANAGEMENT

Implement the academic administration system.

Create modules for:

- Faculties and schools.
- Departments.
- Academic programmes.
- Courses.
- Academic sessions.
- Semesters.
- Academic levels.
- Candidates (people registry for any exam sitter).
- Registration (course / event / open — not course-only).
- Candidate enrolment (programme linkage when academic).
- Lecturer assignments.

Support:

- CSV candidate imports (Excel via CSV export).
- Bulk registration.
- Duplicate validation (`candidate_number`).
- Candidate status management.
- Academic history via enrolment + registration rows.
- Candidate search and filtering.
- Candidate profile management.
- Registration validation feeding eligibility.

Maintain historical academic records.

Ensure every record belongs to the appropriate institution.

Create APIs for retrieving eligible candidates by registration scope (course/session/semester/level, event label, or open/exam).

Build Central Core screens under **Candidates** (registry + Registration) and **Academic** (structure entities), plus backend services, migrations, tests and documentation.

See [central-core-ui.md](../central-core-ui.md) and [phase-05-notes.md](./phase-05-notes.md).

## Phase Acceptance Criteria

- Academic structures can be created and maintained.
- Candidates can be imported and linked when needed.
- Duplicate and invalid records are handled.
- Lecturer-course assignments work.
- Examination eligibility can be determined from registration records (course / event / open).
