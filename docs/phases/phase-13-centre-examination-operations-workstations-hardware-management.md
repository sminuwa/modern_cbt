# Phase 13 – Centre Examination Operations, Workstations & Hardware Management

**Stage C – CENTRE INFRASTRUCTURE**

> Status: `done` (Runtime APIs + Manager core surfaces; attendance/hall-readiness UI partial — see notes)

Implementation notes (authoritative for shipped behaviour): [phase-13-notes.md](./phase-13-notes.md) · Ops guide: [centre/docs/phase-13-ops.md](../../centre/docs/phase-13-ops.md)

---

**Objective:** Make the Centre Runtime ready to operate the examination environment.

### Modules

#### Examination Operations

- Synchronized examinations.
- Examination schedules.
- Candidate assignments.
- Package verification.
- Examination readiness.

#### Attendance

- Candidate check-in.
- Manual verification.
- Camera verification status.
- Fingerprint verification status.
- Attendance reports.

#### Workstations

- Computer registration.
- Unique device ID.
- IP address.
- Client version.
- Connection status.
- Examination assignment.

#### Hardware

- Webcams.
- Fingerprint readers.
- Smart card readers.
- QR/barcode scanners.
- Device diagnostics.
- Driver information.

### Coding Agent Prompt

# PHASE 13 – CENTRE EXAMINATION OPERATIONS, WORKSTATIONS AND HARDWARE MANAGEMENT

Implement Centre Runtime operational modules and their Centre Manager interfaces.

## Examination Management

Display:

- Downloaded examinations.
- Examination schedules.
- Eligible candidates.
- Package versions.
- Examination readiness.
- Examination status.

## Attendance

Implement:

- Candidate lookup.
- Candidate check-in.
- Manual verification.
- Biometric verification outcomes.
- Photograph evidence references.
- Duplicate attendance protection.

## Workstations

Implement:

- Workstation registration.
- Unique workstation identity.
- IP address.
- Client version.
- Device health.
- Online/offline status.
- Candidate assignment.
- Workstation availability.

## Hardware Registry

Support:

- Webcams.
- Fingerprint scanners.
- Smart card readers.
- QR/barcode scanners.

Track manufacturer, model, driver version and connection status.

## Monitoring

Use WebSockets for real-time status updates.

Build Centre Manager screens for workstation monitoring, attendance and examination readiness.

All examination and attendance operations must remain available without cloud connectivity.

Provide APIs, database migrations, frontend interfaces, tests and documentation.

## Phase Acceptance Criteria

- Centre administrators can view synchronized examinations.
- Workstations can register and report status.
- Attendance can be recorded locally.
- Hardware devices can be registered and diagnosed.
- Real-time workstation status works.
- Centre operations continue offline.

---

# STAGE D – CANDIDATE DESKTOP CLIENT
