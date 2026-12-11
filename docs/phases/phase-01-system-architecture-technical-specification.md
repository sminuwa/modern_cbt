# Phase 01 – System Architecture & Technical Specification

**Stage A – FOUNDATION**

> Status: `done` (architecture pack written; awaiting product-owner approval)

**Architecture pack:** [docs/architecture/](../architecture/README.md)

---

**Objective:** Define the entire system before feature development.

### Scope

- Three application boundaries plus the Centre Runtime.
- Multi-tenant architecture.
- College and commercial centre models.
- Examination lifecycle.
- Master-to-centre synchronization.
- Centre-to-candidate communication.
- Offline-first architecture.
- Network architecture.
- Security and biometric architecture.
- Deployment topology.
- Failure recovery.

### Coding Agent Prompt

# PHASE 01 – SYSTEM ARCHITECTURE AND TECHNICAL SPECIFICATION

Act as the Principal Software Architect for a distributed Computer-Based Testing platform.

The system contains four independently managed components:

1. Master Platform: Laravel + Vue 3.
2. Centre Manager: Tauri 2 + Rust + Vue 3.
3. Centre Runtime: Rust + Axum + Tokio + PostgreSQL.
4. Candidate Client: Tauri 2 + Rust + Vue 3.

## Product Responsibilities

### MASTER

- Multi-college administration.
- Lecturers and examination officers.
- Academic management.
- Candidate management.
- Question banks.
- Examination creation and approval.
- Publishing and centre assignment.
- Institutional results.

### CENTRE MANAGER

- Native desktop administration.
- Network configuration.
- Centre configuration.
- Runtime management.
- Workstation monitoring.
- Hardware diagnostics.
- Synchronization monitoring.

### CENTRE RUNTIME

- Windows background service.
- Local PostgreSQL.
- LAN API.
- Candidate authentication.
- Attendance.
- Examination execution.
- Answer processing.
- Result calculation.
- Cloud synchronization.
- Workstation communication.

### CANDIDATE CLIENT

- Secure desktop examination application.
- Workstation registration.
- Candidate authentication.
- Camera and fingerprint integration.
- Examination interface.
- Answer persistence and submission.

## Deliverables

Produce:

1. System architecture document.
2. Application responsibility matrix.
3. Component diagrams.
4. Database architecture.
5. Entity relationship diagrams.
6. Cloud synchronization architecture.
7. LAN communication architecture.
8. Native desktop architecture.
9. Network configuration design.
10. Authentication and authorization architecture.
11. Offline operation specification.
12. Biometric security specification.
13. Failure recovery architecture.
14. Deployment architecture.
15. Architecture decision records.

Support multiple colleges, multiple centres per college and commercial centres serving multiple institutions.

Do not implement application features yet.

All major architectural decisions must be documented and approved before proceeding.

## Phase Acceptance Criteria

- The four components and their responsibilities are clearly defined.
- Data ownership is documented.
- Cloud and LAN communication paths are documented.
- Offline examination operation is specified.
- Security and failure-recovery decisions are documented.
- Architecture diagrams and decision records are reviewed and approved.
