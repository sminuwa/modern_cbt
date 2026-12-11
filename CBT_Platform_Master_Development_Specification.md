# CBT Platform – Master Development Specification

## Revised Architecture

The platform consists of four independently managed components:

1. **Master Platform:** Laravel + Vue 3 – online college administration and examination configuration.
2. **Centre Manager:** Tauri + Rust + Vue 3 – native Windows administration application.
3. **Centre Runtime:** Rust + Axum – Windows background service responsible for local API, database, synchronization and examination operations.
4. **Candidate Client:** Tauri + Rust + Vue 3 – secure Windows examination application with camera and fingerprint integration.

The Centre Manager and Centre Runtime will be distributed together in one installation package, but will run independently. Closing the Manager must never interrupt an active examination.

# 1. Technology Stack

| Component | Technology |
|---|---|
| Master backend | Laravel Rust |
| Master frontend | Vue 3 + with tailwind |
| Master database | PostgreSQL |
| Master background jobs | Recommended rust background jobs |
| Centre Manager | Tauri 2 + Rust + Vue 3 |
| Centre Runtime | Rust + Axum + Tokio |
| Centre database | PostgreSQL |
| Rust database layer | SQLx |
| Candidate Client | Tauri 2 + Rust + Vue 3 |
| Styling | Tailwind CSS |
| Cloud communication | REST + HTTPS |
| Centre communication | HTTPS + WebSocket |
| Local discovery | UDP broadcast / mDNS / QR |
| Documentation | OpenAPI |
| Centre OS | Windows 10/11 |
| Candidate OS | Windows 10/11 |

**Architecture principle:** Laravel owns institutional administration. The Centre Runtime owns local examination execution. The Candidate Client owns the candidate interaction environment. The Centre Manager administers the Centre Runtime.

# 2. Development Roadmap

The project is divided into 21 development phases across six stages.

## Stage A – Foundation

- Phase 01: System Architecture & Technical Specification
- Phase 02: Repository & Development Infrastructure
- Phase 03: Shared API Contracts & Security Foundation

## Stage B – Master Platform

- Phase 04: Multi-Tenant College & User Management
- Phase 05: Academic Structure & Candidate Management
- Phase 06: Question Bank Management
- Phase 07: Examination Configuration & Creation
- Phase 08: Examination Approval, Publishing & Distribution Preparation

## Stage C – Centre Infrastructure

- Phase 09: Examination Centre Registration & Management
- Phase 10: Native Centre Manager & Centre Runtime Architecture
- Phase 11: Network Configuration, LAN Discovery & Installation Management
- Phase 12: Master-to-Centre Synchronization Engine
- Phase 13: Centre Examination Operations, Workstations & Hardware Management

## Stage D – Candidate Desktop Client

- Phase 14: Native Candidate Client & Secure Examination Environment
- Phase 15: Biometric Attendance & Hardware Integration
- Phase 16: Examination Engine & Candidate Experience

## Stage E – Examination Operations

- Phase 17: Examination Monitoring & Incident Management
- Phase 18: Scoring, Results & Moderation
- Phase 19: Reporting, Analytics & Institutional Administration

## Stage F – Production Readiness

- Phase 20: Security, Quality Assurance & Load Testing
- Phase 21: Deployment, Installation & Institutional Rollout

---

# STAGE A – FOUNDATION

## Phase 01 – System Architecture & Technical Specification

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

---

## Phase 02 – Repository & Development Infrastructure

**Objective:** Establish the codebases and development environments.

### Scope

- Initialize Laravel.
- Initialize Vue 3 applications.
- Initialize Rust workspace.
- Initialize Tauri Manager.
- Initialize Centre Runtime.
- Initialize Tauri Candidate Client.
- Configure PostgreSQL.
- Configure migrations.
- Configure CI/CD.
- Configure logging and error handling.
- Establish testing standards.

### Coding Agent Prompt

# PHASE 02 – REPOSITORY AND DEVELOPMENT INFRASTRUCTURE

Set up the complete CBT project repository based on Phase 01.

Create:

```text
master/
  backend/       # Laravel
  frontend/      # Vue 3 + TypeScript

centre/
  apps/
    centre-manager/   # Tauri + Vue 3
    centre-runtime/   # Rust + Axum
  crates/             # Shared Rust modules

client/
  # Tauri + Rust + Vue 3

shared/
  api-contracts/
  schemas/
  documentation/

infrastructure/
  docker/
  deployment/
  scripts/
  installers/
```

Configure:

- PostgreSQL development databases.
- Redis for Master queues where appropriate.
- Rust workspace.
- SQLx.
- Laravel migrations.
- Vue build tooling.
- Tauri build tooling.
- Code formatting and linting.
- Unit and integration testing.
- CI pipelines.
- Structured logging.
- Environment management.

Each application must build and run independently.

Provide complete developer setup documentation.

Do not implement business features yet.

## Phase Acceptance Criteria

- All four components have initialized project structures.
- Each component can be built independently.
- Database connections and migrations work.
- Formatting, linting and test commands are documented.
- CI executes the agreed baseline checks.
- Developer setup instructions are verified.

---

## Phase 03 – Shared API Contracts & Security Foundation

**Objective:** Establish communication standards across all applications.

### Scope

- REST conventions.
- API versioning.
- UUIDs.
- Authentication.
- Centre registration tokens.
- Workstation credentials.
- Digital signatures.
- Idempotency.
- Error responses.
- Examination package schemas.
- Event contracts.
- OpenAPI specifications.

### Coding Agent Prompt

# PHASE 03 – SHARED API CONTRACTS AND SECURITY FOUNDATION

Implement the shared communication contracts for Master, Centre Manager, Centre Runtime and Candidate Client.

Establish:

1. Versioned REST APIs.
2. OpenAPI documentation.
3. Standard JSON schemas.
4. UUID identifiers.
5. Standard error responses.
6. Authentication token structures.
7. Centre registration credentials.
8. Workstation authentication.
9. Idempotency-key conventions.
10. Digital package signatures.
11. Examination package manifests.
12. Synchronization event schemas.
13. API compatibility rules.

Use TLS for communication across networks.

Implement signed, scoped and revocable credentials.

Define separate authorization rules for:

- Master users.
- Centre administrators.
- Centre Runtime.
- Candidate workstations.

Never expose examination answer keys through candidate-facing APIs.

Create contract tests for Laravel and Rust implementations.

Do not allow individual applications to independently invent incompatible communication formats.

## Phase Acceptance Criteria

- OpenAPI specifications are available.
- Shared schemas are versioned.
- Authentication and authorization contracts are documented.
- Package signing and verification contracts are defined.
- Contract tests run successfully.
- Error and idempotency conventions are consistent.

---

# STAGE B – MASTER PLATFORM

## Phase 04 – Multi-Tenant College & User Management

**Objective:** Allow multiple colleges to operate independently on the same cloud platform.

### Scope

- College registration.
- College profile and branding.
- Tenant settings.
- User management.
- Lecturers.
- Examination officers.
- HODs.
- Registrars.
- Role-based permissions.
- Department-level access.
- Audit trails.

### Coding Agent Prompt

# PHASE 04 – MULTI-TENANT COLLEGE AND USER MANAGEMENT

Implement the institutional administration module using Laravel and Vue 3.

## College Management

- Register and manage colleges.
- Configure institutional profiles.
- Configure branding.
- Configure academic settings.
- Activate and deactivate institutions.
- Maintain institution-specific policies.

## Multi-Tenancy

Use tenant_id-based isolation with PostgreSQL Row-Level Security where appropriate.

Establish tenant context securely from authenticated server-side identity.

Never trust a tenant_id supplied by an untrusted frontend request.

## User Management

Support:

- Super administrators.
- College administrators.
- Lecturers.
- Examination officers.
- HODs.
- Registrars.
- Other authorized staff.

## Permissions

Implement granular permissions, including:

- colleges.manage
- users.manage
- candidates.manage
- questions.create
- questions.review
- exams.create
- exams.edit
- exams.submit
- exams.review
- exams.approve
- exams.publish
- centres.manage
- results.view
- results.approve

Support assignment to departments, programmes and courses.

Record sensitive administrative actions in the audit system.

Deliver migrations, models, policies, APIs, Vue interfaces, tests and documentation.

## Phase Acceptance Criteria

- Colleges can be registered and managed.
- Users can be assigned roles and permissions.
- Tenant isolation is verified through automated tests.
- Department and course-level authorization works.
- Sensitive actions are audited.

---

## Phase 05 – Academic Structure & Candidate Management

**Objective:** Build the academic records and candidate eligibility foundation.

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
- Registration (modes: course | event | open).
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

Build Central Core screens under Candidates (registry + Registration) and Academic (structure entities), plus backend services, migrations, tests and documentation.

## Phase Acceptance Criteria

- Academic structures can be created and maintained.
- Candidates can be imported and enrolled.
- Duplicate and invalid records are handled.
- Lecturer-course assignments work.
- Examination eligibility can be determined from academic records.

---

## Phase 06 – Question Bank Management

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

---

## Phase 07 – Examination Configuration & Creation

**Objective:** Allow lecturers to assemble examinations from their question banks.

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

---

## Phase 08 – Examination Approval, Publishing & Distribution Preparation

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

## Phase 09 – Examination Centre Registration & Management

**Objective:** Register and authorize physical examination centres.

### Scope

- College-owned centres.
- Commercial centres.
- Centre administrators.
- Centre capacity.
- Centre Server registration.
- Server identity.
- Centre authorization.
- Centre activation.
- Multiple college assignments.
- Centre monitoring.

### Coding Agent Prompt

# PHASE 09 – EXAMINATION CENTRE REGISTRATION AND MANAGEMENT

Implement centre registration and administration in Master.

Support two centre models:

1. College-owned examination centres.
2. Independent commercial examination centres serving multiple colleges.

Each centre must have:

- Unique Centre ID.
- Centre name.
- Location.
- Address.
- Capacity.
- Administrator.
- Institutional authorizations.
- Operational status.

Each Centre Runtime must register with:

- Unique Server ID.
- Server identity.
- Centre association.
- Device identity.
- Software version.
- Authentication credentials.
- Activation status.

Allow Master administrators to:

- Approve centres.
- Activate or suspend centres.
- Revoke servers.
- Assign examinations.
- Monitor synchronization.
- View centre capacity.
- View operational history.

Shared commercial centres must maintain strict data separation between colleges.

Deliver migrations, APIs, frontend, tests and documentation.

## Phase Acceptance Criteria

- College-owned and commercial centres can be registered.
- Centre Runtime identities can be activated and revoked.
- Multiple institutional authorizations are supported.
- Centre capacity and operational status are visible.
- Tenant and institution data separation is tested.

---

## Phase 10 – Native Centre Manager & Centre Runtime Architecture

**Objective:** Build the Centre Server as a native Windows product.

This phase replaces the former browser-based Centre Server administration approach.

### Component A: Centre Manager

Technology: Tauri 2 + Rust + Vue 3.

Responsibilities:

- Native administration interface.
- Centre activation.
- Network settings.
- Server status.
- Runtime controls.
- Database health.
- Workstation management.
- Hardware diagnostics.
- Synchronization monitoring.
- Backup management.
- Centre configuration.

### Component B: Centre Runtime

Technology: Rust + Axum + Tokio + SQLx.

Responsibilities:

- Windows background service.
- Local API.
- WebSocket service.
- PostgreSQL.
- Authentication.
- Examination execution.
- Answer persistence.
- Attendance.
- Scoring.
- Synchronization.
- Workstation communication.

### Project Structure

```text
centre/
│
├── apps/
│   ├── centre-manager/
│   │   ├── src/
│   │   └── src-tauri/
│   │
│   └── centre-runtime/
│       └── src/
│
├── crates/
│   ├── centre-core/
│   ├── centre-api/
│   ├── centre-auth/
│   ├── centre-database/
│   ├── centre-sync/
│   ├── centre-exam/
│   ├── centre-attendance/
│   ├── centre-scoring/
│   ├── centre-network/
│   ├── centre-workstations/
│   ├── centre-hardware/
│   └── centre-audit/
│
├── migrations/
├── installers/
└── docs/
```

### Coding Agent Prompt

# PHASE 10 – NATIVE CENTRE MANAGER AND CENTRE RUNTIME

Build the Centre Server as a native Windows desktop administration application backed by an independent Rust background service.

## A. CENTRE MANAGER

Technology:

- Tauri 2.
- Rust.
- Vue 3.
- TypeScript.
- Tailwind CSS.

Implement:

- Centre dashboard.
- Centre activation.
- Server status.
- Runtime status.
- Database status.
- Network configuration interface.
- Workstation management.
- Examination management.
- Hardware diagnostics.
- Synchronization dashboard.
- Logs and diagnostics.
- Backup controls.

## B. CENTRE RUNTIME

Technology:

- Rust.
- Axum.
- Tokio.
- SQLx.
- PostgreSQL.

Implement:

- Windows background service.
- Local REST API.
- WebSocket server.
- Authentication.
- Database integration.
- Background processing.
- Health endpoints.
- Graceful shutdown.
- Structured logging.
- Local service configuration.

The Runtime must operate independently of the Manager.

Closing the Manager must never stop the Runtime or disconnect active examination sessions.

The Manager must communicate with the Runtime through an authenticated local IPC mechanism or protected localhost API.

Never expose administrative service controls to candidate workstations.

## Windows Service

Implement:

- Automatic startup.
- Recovery after service failure.
- Graceful shutdown.
- Service health monitoring.
- Controlled restart.
- Database readiness checks.

## Database

Initialize and manage the local PostgreSQL database through a controlled installer and service setup.

Do not expose PostgreSQL directly to the LAN.

## Acceptance Criteria

Demonstrate:

1. Centre Manager launches successfully.
2. Centre Runtime runs as a Windows service.
3. Manager can close without stopping Runtime.
4. Runtime automatically starts after Windows restart.
5. Local health endpoints work.
6. Manager can diagnose Runtime and database failures.

Provide complete source code, tests and documentation.

## Phase Acceptance Criteria

- Centre Manager and Runtime are separate processes.
- Runtime runs as a Windows service.
- Manager can close without affecting the Runtime.
- Runtime recovers after Windows restart.
- PostgreSQL is not exposed to candidate workstations.
- Local administration communication is authenticated.

---

## Phase 11 – Network Configuration, LAN Discovery & Installation Management

**Objective:** Make centre deployment easy for institutional ICT officers.

### Network Configuration

- Ethernet interface discovery.
- Wi-Fi interface discovery.
- DHCP configuration.
- Static IPv4 configuration.
- Subnet mask.
- Gateway.
- DNS.
- API port.
- Server hostname.
- Firewall rules.
- IP conflict detection.
- Network diagnostics.

### Example Network

| Device | IP address |
|---|---|
| Centre Server | 192.168.10.10 |
| Candidate PC 01 | 192.168.10.101 |
| Candidate PC 02 | 192.168.10.102 |
| Candidate PC 03 | 192.168.10.103 |
| Candidate PC 100 | 192.168.10.200 |

All devices communicate over the local network.

### Discovery Options

1. Manual server IP.
2. QR code provisioning.
3. UDP discovery.
4. mDNS or local DNS.

### Coding Agent Prompt

# PHASE 11 – NETWORK CONFIGURATION, LAN DISCOVERY AND INSTALLATION MANAGEMENT

Implement network administration and installation support for the native Centre Manager.

## Network Discovery

Discover available:

- Ethernet adapters.
- Wi-Fi adapters.
- Network interfaces.
- Current IPv4 addresses.
- Subnet masks.
- Gateways.
- DNS servers.
- Interface status.

## Network Configuration

Support:

- DHCP.
- Static IPv4.
- IP address.
- Subnet mask.
- Default gateway.
- DNS.
- API listening address.
- API port.
- Server hostname.

Network changes must require explicit administrator approval.

Validate configuration before applying changes.

Provide a recovery mechanism if network changes disconnect the Centre Manager.

Do not automatically overwrite existing network settings.

## Firewall

Create an installation-time firewall configuration.

Restrict the Centre Runtime API and WebSocket service to authorized local networks.

Never expose PostgreSQL directly to candidate computers.

## Workstation Discovery

Support:

- Manual server address.
- QR code provisioning.
- UDP broadcast discovery.
- Optional mDNS discovery.

Discovery must verify centre identity and server authorization.

Do not automatically trust arbitrary servers found on the LAN.

## Security

Use HTTPS for candidate-to-centre communication, with a properly provisioned and trusted local certificate strategy.

## Installer

Create a Windows installer that:

- Installs Centre Runtime.
- Installs Centre Manager.
- Configures PostgreSQL.
- Registers Windows services.
- Applies firewall rules.
- Initializes databases.
- Performs network diagnostics.
- Provides centre activation.

Where privileged network configuration is required, use a narrowly scoped elevated helper and request explicit administrator confirmation.

Deliver working installers and documentation.

## Phase Acceptance Criteria

- Network interfaces are detected.
- DHCP and static IP configuration are supported.
- Network changes require confirmation.
- Firewall rules are restricted to required traffic.
- Candidate workstations can discover or manually connect to the Centre Runtime.
- Server identity is verified.
- Network recovery procedures are tested.

---

## Phase 12 – Master-to-Centre Synchronization Engine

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

---

## Phase 13 – Centre Examination Operations, Workstations & Hardware Management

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

## Phase 14 – Native Candidate Client & Secure Examination Environment

**Objective:** Build the desktop application installed on every examination workstation.

**Technology:** Tauri 2 + Rust + Vue 3 + TypeScript.

### Features

- Application startup.
- Workstation registration.
- Centre Server discovery.
- Centre identity verification.
- Candidate login.
- Examination eligibility.
- Examination instructions.
- Examination interface.
- Local answer queue.
- Automatic answer saving.
- Submission.
- Session termination.

### Security

- Windows kiosk mode.
- Restricted navigation.
- Developer tools restrictions.
- Clipboard restrictions.
- Unauthorized application switching restrictions.
- Application lifecycle monitoring.
- Crash recovery.
- Secure local storage.

The application should integrate with Windows Assigned Access and application control policies. Tauri alone cannot guarantee complete operating-system lockdown.

### Coding Agent Prompt

# PHASE 14 – NATIVE CANDIDATE CLIENT AND SECURE EXAMINATION ENVIRONMENT

Build the Candidate Client using Tauri 2, Rust and Vue 3 with TypeScript.

## Application Lifecycle

Implement:

1. Secure application startup.
2. Centre Server discovery.
3. Manual server address configuration.
4. QR-based workstation provisioning.
5. Workstation registration.
6. Workstation authentication.
7. Centre identity verification.
8. Candidate authentication.
9. Examination eligibility.
10. Examination instructions.
11. Examination launch.
12. Submission.
13. Session termination.

## Desktop Security

Implement:

- Full-screen examination mode.
- Restricted application navigation.
- Restricted developer tools.
- Controlled clipboard access.
- Application lifecycle monitoring.
- Unauthorized termination detection.
- Secure local storage.
- Authorized recovery.

Integrate with Windows Assigned Access and application control policies.

Do not rely on Tauri alone for operating-system-level security.

## Centre Communication

Communicate with Centre Runtime over secured LAN connections.

Support:

- Server health checking.
- Connection retries.
- Reconnection.
- Local answer queue.
- Submission acknowledgement.
- Server certificate validation.

The client must not require internet access.

Create Windows installers and provide version management, automated tests and deployment documentation.

## Phase Acceptance Criteria

- Candidate Client installs on supported Windows workstations.
- Workstation registration works.
- Centre discovery and manual configuration work.
- Candidate authentication and eligibility checks work.
- Kiosk configuration is documented and tested.
- Client operates without internet access.

---

## Phase 15 – Biometric Attendance & Hardware Integration

**Objective:** Integrate the physical hardware required to identify candidates and record attendance.

### Camera Functionality

- Camera discovery.
- Camera preview.
- Photograph capture.
- Photograph quality validation.
- Face verification adapter.
- Optional periodic examination snapshots.
- Incident evidence.

### Fingerprint Functionality

- Scanner discovery.
- Fingerprint capture.
- Template handling.
- 1:1 identity matching.
- Verification outcomes.
- Hardware failure handling.

### Additional Hardware

- QR scanner.
- Barcode scanner.
- Smart card reader.

### Attendance Workflow

```text
Candidate enters candidate number
          |
          v
Centre validates eligibility
          |
          v
Camera captures photograph
          |
          v
Fingerprint verification
          |
          v
Centre records attendance
          |
          v
Workstation assigned
          |
          v
Examination authorized
```

Manual verification by an examination officer must be supported.

### Coding Agent Prompt

# PHASE 15 – BIOMETRIC ATTENDANCE AND HARDWARE INTEGRATION

Extend the Candidate Client with a modular Rust hardware abstraction layer.

## Hardware Interfaces

Create adapters for:

- USB webcams.
- Fingerprint scanners.
- Smart card readers.
- QR scanners.
- Barcode scanners.

## Camera

Implement:

- Device discovery.
- Device selection.
- Live preview.
- Photograph capture.
- Capture quality validation.
- Secure photograph transfer.
- Configurable examination snapshots.
- Face verification adapter interface.

## Fingerprint

Implement:

- Scanner discovery.
- Manufacturer SDK adapters.
- Fingerprint capture.
- Secure template processing.
- 1:1 candidate verification.
- Verification outcome.
- Device error recovery.

Do not assume all fingerprint scanners use the same SDK.

Start with one documented, supported fingerprint scanner model.

## Attendance

Implement:

1. Candidate identification.
2. Eligibility validation.
3. Photograph capture where required.
4. Fingerprint verification where required.
5. Attendance registration.
6. Verification audit record.
7. Workstation allocation.
8. Examination authorization.

Provide manual verification as a fallback.

## Privacy

- Encrypt biometric templates.
- Avoid unnecessary retention of raw fingerprint images.
- Separate biometric records by institution.
- Restrict biometric access.
- Support retention and deletion policies.
- Do not expose biometric templates to the candidate-facing interface.

Implement hardware simulation so tests can run without physical devices.

Deliver integration documentation and hardware compatibility tests.

## Phase Acceptance Criteria

- Camera devices can be discovered and tested.
- Photograph capture works.
- One supported fingerprint scanner can perform 1:1 verification.
- Manual verification fallback works.
- Biometric data is protected.
- Hardware failures do not permanently block authorized attendance workflows.

---

## Phase 16 – Examination Engine & Candidate Experience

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

## Phase 17 – Examination Monitoring & Incident Management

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

---

## Phase 18 – Scoring, Results & Moderation

**Objective:** Process examination submissions and return authoritative results to the Master Platform.

### Scoring Support

- Single-choice MCQ.
- Multiple-select.
- True/False.
- Fill-in-the-blank.
- Short-answer rules.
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
- Fill-in-the-blank.
- Short-answer rules.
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

---

## Phase 19 – Reporting, Analytics & Institutional Administration

**Objective:** Provide meaningful institutional and operational reports.

### Master Reports

- Candidate performance.
- Course performance.
- Department performance.
- Faculty performance.
- Attendance.
- Pass/fail statistics.
- Question analysis.
- Lecturer activity.
- Centre utilization.

### Centre Reports

- Daily attendance.
- Examination activity.
- Workstation utilization.
- Hardware availability.
- Biometric verification.
- Incidents.
- Submission reconciliation.
- Synchronization history.

### Coding Agent Prompt

# PHASE 19 – REPORTING, ANALYTICS AND INSTITUTIONAL ADMINISTRATION

Implement reporting and analytics across Master and Centre.

## Master Reports

- Candidate performance.
- Course performance.
- Department performance.
- Faculty performance.
- Attendance.
- Pass/fail distribution.
- Question bank utilization.
- Examination centre performance.
- Lecturer activity.

## Centre Reports

- Attendance.
- Examination activity.
- Workstation utilization.
- Hardware availability.
- Biometric verification.
- Incidents.
- Submission status.
- Synchronization history.

## Question Analytics

Calculate:

- Correct response rate.
- Incorrect response rate.
- Distractor selection distribution.
- Question difficulty indicators.
- Average response time where available.

## Export

Support CSV, Excel and PDF.

## Performance

Use proper database indexes, pagination, aggregation and background processing.

Enforce tenant-level and role-level authorization on every report.

Create professional Vue 3 dashboards and automated report accuracy tests.

## Phase Acceptance Criteria

- Required Master reports are available.
- Centre operational reports are available.
- Export functionality works.
- Report calculations are tested.
- Tenant and role restrictions are enforced.
- Large reports do not block normal examination operations.

---

# STAGE F – PRODUCTION READINESS

## Phase 20 – Security, Quality Assurance & Load Testing

**Objective:** Validate the entire ecosystem under realistic examination conditions.

### Security Testing

- Tenant isolation.
- Authentication bypass.
- Unauthorized examination access.
- Answer-key exposure.
- Package tampering.
- Credential theft.
- Privilege escalation.
- API abuse.
- Desktop application tampering.
- Biometric exposure.
- Audit manipulation.

### Load Testing

Test:

- 100 simultaneous candidates.
- 500 simultaneous candidates.
- 1,000 concurrent candidates distributed across centres.
- Rapid answer submissions.
- Simultaneous examination starts.
- Simultaneous submissions.
- Large synchronization batches.

### Failure Testing

- Internet disconnection.
- Centre Runtime restart.
- Windows restart.
- Candidate application crash.
- Database interruption.
- Workstation disconnection.
- Interrupted downloads.
- Duplicate submissions.

### Coding Agent Prompt

# PHASE 20 – SECURITY, QUALITY ASSURANCE AND LOAD TESTING

Perform comprehensive security and production-readiness testing across all four components.

## Security

Test:

- Tenant isolation.
- Authentication.
- Authorization.
- Centre credentials.
- Workstation credentials.
- Package signatures.
- Data encryption.
- Biometric privacy.
- Desktop security.
- Audit integrity.
- Privilege escalation.
- Sensitive data exposure.

## Load Testing

Simulate:

- 100 concurrent candidates.
- 500 concurrent candidates.
- 1,000 candidates distributed across multiple centres.
- High-frequency answer submissions.
- Concurrent examination starts.
- Concurrent submissions.
- Large synchronization batches.

Measure:

- Latency.
- Throughput.
- CPU.
- Memory.
- Database load.
- Network utilization.
- Queue latency.
- Error rates.

Use representative hardware and realistic question sizes.

## Failure Testing

Simulate:

- Internet disconnection.
- Centre Runtime crash.
- Windows restart.
- PostgreSQL interruption.
- Candidate Client crash.
- Network cable disconnection.
- Duplicate requests.
- Interrupted synchronization.

Verify that no acknowledged answer submission is lost.

## Recovery

Test:

- Centre database backups.
- Restoration.
- Service recovery.
- Submission reconciliation.
- Synchronization recovery.
- Standby server recovery where supported.

## Deliverables

Produce:

- Security assessment.
- Automated test reports.
- Load-test reports.
- Failure-recovery reports.
- Performance benchmarks.
- Remediation records.
- Production-readiness assessment.

Do not approve production release while critical security or data-integrity defects remain.

## Phase Acceptance Criteria

- Security tests pass or all critical findings are remediated.
- Load tests meet agreed performance targets.
- Failure scenarios are tested.
- Backup restoration is demonstrated.
- No acknowledged answer submission is lost in tested failure scenarios.
- Production-readiness findings are documented.

---

## Phase 21 – Deployment, Installation & Institutional Rollout

**Objective:** Prepare all applications for actual deployment to colleges and examination centres.

### Master Deployment

- Linux deployment.
- Nginx.
- SSL.
- PostgreSQL.
- Redis where required.
- Queue workers.
- Backups.
- Monitoring.
- Logging.
- Automated deployment.

### Centre Server Deployment

The installer should:

1. Install Centre Manager.
2. Install Centre Runtime.
3. Install PostgreSQL.
4. Create the local database.
5. Run migrations.
6. Register Windows services.
7. Configure automatic startup.
8. Configure firewall.
9. Guide network configuration.
10. Activate the centre.
11. Create the administrator.
12. Run diagnostics.

### Candidate Client Deployment

- Windows installer.
- Workstation registration.
- Centre discovery.
- Kiosk setup.
- Hardware compatibility test.
- Application updates.
- Diagnostics.

### Coding Agent Prompt

# PHASE 21 – DEPLOYMENT, INSTALLATION AND INSTITUTIONAL ROLLOUT

Prepare the complete CBT ecosystem for production.

## MASTER

Create deployment automation for:

- Laravel.
- Vue 3.
- PostgreSQL.
- Redis where required.
- Nginx.
- SSL.
- Queue workers.
- Scheduled jobs.
- Database migrations.
- Backups.
- Monitoring.
- Logging.

## CENTRE INSTALLER

Create a professional Windows installation package.

Install:

- Centre Manager.
- Centre Runtime.
- PostgreSQL.
- Required dependencies.

Configure:

- Database.
- Windows services.
- Automatic startup.
- Firewall.
- Local API.
- Network settings.
- Centre activation.
- Initial administrator.

Provide an installation wizard and network diagnostics.

## CANDIDATE CLIENT INSTALLER

Implement:

- Windows installer.
- Workstation registration.
- Centre Server configuration.
- QR provisioning.
- Kiosk configuration.
- Hardware compatibility checking.
- Version management.
- Diagnostics.
- Recovery.

## SOFTWARE UPDATES

Implement signed updates.

Maintain compatibility between:

- Master API.
- Centre Runtime.
- Examination package schemas.
- Candidate Client.

Never introduce breaking updates during active examinations.

## DOCUMENTATION

Provide:

- College onboarding guide.
- Centre installation guide.
- Centre network configuration guide.
- Workstation installation guide.
- Lecturer manual.
- Examination officer manual.
- Candidate guide.
- Backup and recovery manual.
- Technical support documentation.

Deliver production-ready applications, installers, deployment scripts and operational documentation.

## Phase Acceptance Criteria

- Master can be deployed using documented automation.
- Centre Manager and Runtime install successfully.
- Runtime starts automatically after Windows restart.
- Centre network configuration is completed successfully.
- Candidate Client can be installed and provisioned.
- Software update compatibility is tested.
- Institutional onboarding and operational documentation is complete.

---

# CBT PLATFORM – GLOBAL AGENT DEVELOPMENT RULES

You are contributing to a distributed, multi-tenant Computer-Based Testing platform.

## 1. Architecture

The platform consists of four components:

- Master: Laravel + Vue 3.
- Centre Manager: Tauri + Rust + Vue 3.
- Centre Runtime: Rust + Axum + PostgreSQL.
- Candidate Client: Tauri + Rust + Vue 3.

Maintain the responsibility boundaries.

Do not introduce unapproved architectural changes.

## 2. Database

- Use migrations.
- Use UUIDs for distributed identifiers.
- Maintain appropriate foreign keys and indexes.
- Enforce tenant isolation.
- Preserve historical examination records.
- Never destructively modify published examination data.
- Document schema changes.

## 3. Security

- Enforce authorization on every sensitive operation.
- Never expose answer keys to Candidate Client.
- Encrypt sensitive data.
- Verify examination package signatures.
- Protect biometric information.
- Maintain tamper-evident audit records.
- Never trust workstation clocks for examination deadlines.

## 4. Offline Operation

Centre Runtime must function without internet connectivity.

Candidate Client must communicate with Centre Runtime over the local network.

Implement:

- Durable answer persistence.
- Idempotent submissions.
- Retry queues.
- Synchronization checkpoints.
- Duplicate-event protection.
- Recovery after application and server restarts.

Never discard acknowledged submissions.

## 5. Centre Architecture

Centre Manager and Centre Runtime are separate processes.

Closing Centre Manager must not stop Centre Runtime.

Centre Runtime must run as a Windows background service.

Do not expose PostgreSQL to candidate workstations.

Do not allow candidate workstations to access administrative APIs.

Network changes require explicit administrator authorization.

## 6. Hardware

Implement hardware adapters rather than hardcoding a single manufacturer.

Provide simulated hardware for development and automated testing.

Never assume all fingerprint scanners use identical SDKs.

## 7. Development Process

Before implementation:

1. Read architecture documentation.
2. Read API contracts.
3. Inspect existing code.
4. Identify dependencies.
5. Prepare an implementation plan.

After implementation:

1. Format code.
2. Run linting.
3. Run unit tests.
4. Run integration tests.
5. Test authorization.
6. Test data isolation.
7. Test failure handling.
8. Update documentation.

## 8. Phase Completion Report

Every agent must provide:

- Features implemented.
- Files and modules created.
- Database changes.
- API endpoints.
- Tests executed.
- Test results.
- Known limitations.
- Security considerations.
- Outstanding dependencies.
- Recommended next phase.

Do not claim a feature is complete if it is only a placeholder.

Do not proceed past a phase's acceptance criteria without demonstrating that they work.

Prioritize examination integrity, offline reliability, data consistency, security and maintainability.
