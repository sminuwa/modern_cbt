# Phase 17 – Examination Monitoring & Incident Management

**Stage E – EXAMINATION OPERATIONS**

> Status: `done` (V1 — centre Runtime incidents + Manager surfaces; Master Live Monitoring deferred)

---

**Objective:** Allow invigilators and examination officers to monitor examinations in real time.

### Centre Dashboard

- Registered candidates.
- Candidates checked in.
- Candidates writing.
- Completed examinations.
- Available workstations.
- Disconnected workstations.
- Failed verification.
- Active incidents.
- Synchronization status.

### Incident Categories

- Workstation disconnected.
- Client unexpectedly closed.
- Camera unavailable.
- Fingerprint verification failed.
- Examination interrupted.
- Candidate assistance requested.
- Unauthorized activity detected.

### Coding Agent Prompt

# PHASE 17 – EXAMINATION MONITORING AND INCIDENT MANAGEMENT

Implement real-time examination monitoring.

## Dashboard

Display:

- Registered candidates.
- Checked-in candidates.
- Active attempts.
- Completed attempts.
- Available workstations.
- Disconnected workstations.
- Hardware status.
- Biometric verification status.
- Examination incidents.

## Invigilator Module

Allow authorized invigilators to:

- View assigned examinations.
- View candidate attendance.
- Monitor workstation activity.
- View examination progress.
- Record incidents.
- Provide assistance.
- Escalate technical issues.
- Authorize approved recovery.

## Incident Management

Each incident must record:

- Incident ID.
- Candidate.
- Workstation.
- Examination attempt.
- Incident category.
- Description.
- Evidence reference.
- Recorded by.
- Timestamp.
- Resolution status.
- Resolution officer.

Use WebSockets for live monitoring.

Ensure monitoring permissions are separated from result modification permissions.

Do not automatically classify technical failures as misconduct.

Provide complete audit logs and tests.

## Phase Acceptance Criteria

- Centre monitoring updates in real time.
- Invigilator permissions are enforced.
- Incidents can be recorded and resolved.
- Technical incidents are distinguishable from suspected misconduct.
- Monitoring events are auditable.
