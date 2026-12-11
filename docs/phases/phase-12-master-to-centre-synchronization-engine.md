# Phase 12 – Master-to-Centre Synchronization Engine

**Stage C – CENTRE INFRASTRUCTURE**

> Status: `done`

Implementation notes (authoritative for shipped behaviour): [phase-12-notes.md](./phase-12-notes.md) · Sync guide: [centre/docs/phase-12-sync.md](../../centre/docs/phase-12-sync.md)  
Shipped feed includes signed packages + exam-day download window + roster + ack `pull_count`; full enrolment/biometric delta feeds remain deferred.

---

**Objective:** Establish reliable cloud-to-centre and centre-to-cloud communication.

### Master to Centre

- College configuration.
- Candidate records.
- Candidate enrolments.
- Examination packages.
- Examination schedules.
- Centre assignments.
- Authorized biometric references.
- Examination policies.

### Centre to Master

- Attendance.
- Verification results.
- Examination starts.
- Candidate answers and submissions.
- Results.
- Incidents.
- Workstation activity.
- Synchronization history.

### Key Requirements

- Incremental synchronization.
- Signed packages.
- SHA-256 verification.
- Resumable downloads.
- Idempotent events.
- Retries.
- Conflict detection.
- Synchronization checkpoints.
- Dead-letter handling.
- Offline recovery.

### Coding Agent Prompt

# PHASE 12 – MASTER-TO-CENTRE SYNCHRONIZATION ENGINE

Implement synchronization between Laravel Master and Rust Centre Runtime.

## Master-to-Centre

Synchronize:

- Institution configuration.
- Centre authorization.
- Candidates.
- Course enrolments.
- Examination schedules.
- Published examination packages.
- Examination instructions.
- Examination policies.
- Authorized attendance verification references.

## Centre-to-Master

Synchronize:

- Attendance.
- Biometric verification outcomes.
- Examination events.
- Answer records.
- Submissions.
- Results.
- Incidents.
- Workstation events.
- Synchronization status.

## Technical Requirements

Implement:

1. Incremental synchronization.
2. Signed package manifests.
3. SHA-256 integrity verification.
4. Resumable downloads.
5. Idempotent event processing.
6. Exponential retry.
7. Acknowledgement handling.
8. Conflict detection.
9. Synchronization checkpoints.
10. Failed-event recovery.
11. Audit history.
12. Version compatibility.

Use unique event identifiers and versioned schemas.

Define clear ownership rules for every synchronized entity.

Do not let stale centre data overwrite authoritative Master records.

Never discard acknowledged candidate submissions.

The Centre must remain operational without internet connectivity.

Write integration tests for interruptions, duplicate events, prolonged outages and server restarts.

## Phase Acceptance Criteria

- Master data can be synchronized to a centre.
- Signed examination packages are verified.
- Interrupted downloads can resume.
- Duplicate events do not create duplicate records.
- Centre submissions synchronize safely.
- Offline periods do not cause data loss.
- Failed events can be inspected and retried.
