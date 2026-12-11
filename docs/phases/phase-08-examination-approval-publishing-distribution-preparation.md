# Phase 08 – Examination Approval, Publishing & Distribution Preparation

**Stage B – MASTER PLATFORM**

> Status: `done`  
> Implementation notes (authoritative for shipped behaviour): [phase-08-notes.md](./phase-08-notes.md) · Packages/unpublish live on **Exams** (standalone Exam Packages nav removed)

---

**Objective:** Implement the examination workflow from lecturer creation to authorized publishing.

### Workflow

```text
Lecturer Creates Examination
          |
          v
     Save Draft
          |
          v
     Submit Exam
          |
          v
   Exam Officer Review
          |
     +----+-----+
     |          |
  Return      Approve
     |          |
  Correct       v
     |       Publish
     |          |
     +------> Versioned Package
                    |
                    v
              Centre Assignment
```

The college must be able to configure direct publishing or approval-based publishing.

### Coding Agent Prompt

# PHASE 08 – EXAMINATION APPROVAL, PUBLISHING AND DISTRIBUTION PREPARATION

Implement a configurable examination workflow.

Support:

1. Direct lecturer publishing.
2. Lecturer submission followed by examination officer approval.
3. Optional departmental approval before examination officer approval.

## Workflow States

- Draft.
- Submitted.
- Under Review.
- Returned for Correction.
- Approved.
- Published.
- Distributed.
- Scheduled.
- In Progress.
- Completed.
- Archived.
- Cancelled.

## Lecturer

- Create drafts.
- Submit examinations.
- View feedback.
- Correct examinations.
- Resubmit.
- Publish directly when authorized.

## Examination Officer

- View pending examinations.
- Preview questions.
- Review marks.
- Review schedules.
- Validate candidate eligibility.
- Approve.
- Return for correction.
- Publish.
- Assign centres.

## Publishing

Create immutable examination versions.

Generate signed examination distribution packages.

Any changes to a published examination must create a new version and follow the configured approval policy.

Record all workflow transitions in an append-only audit log.

Implement notifications and workflow dashboards.

Do not allow silent modification of published examination content.

## Phase Acceptance Criteria

- Both direct-publishing and approval-based workflows work.
- Examination officers can review and return examinations.
- Publishing creates an immutable version.
- Centre assignment is supported.
- Every workflow transition is auditable.

---

# STAGE C – CENTRE INFRASTRUCTURE
