# 4. Database Architecture

## Overview

Two PostgreSQL estates:

1. **Master DB** — multi-tenant cloud database for institutional administration.
2. **Centre DB** — per-centre local database for offline examination execution.

Both use **UUIDs** for distributed identifiers. Local surrogate keys are allowed only as non-replicated internals.

## Master database

### Tenancy strategy

- **Shared database, shared schema**, with `college_id` (UUID) on tenant-owned tables.
- Super-admin / platform tables are unscoped.
- All tenant queries must enforce college scope in application services and policies.
- Commercial centre rows are platform-level entities that link to colleges via assignment tables.

### Core domains (Master)

| Domain | Examples |
|---|---|
| Identity | users, roles, permissions, college_memberships |
| Tenancy | colleges, college_settings |
| Academic | faculties, departments, programmes, courses, enrollments |
| Candidates | candidates, candidate_identifiers |
| Question bank | question_banks, questions, options, media_assets, tags |
| Examinations | examinations, exam_sections, exam_questions, blueprints, schedules |
| Workflow | exam_approvals, publications |
| Centres | centres, centre_credentials, centre_college_links, exam_centre_assignments |
| Packages | examination_packages, package_signatures, distribution_jobs |
| Results | result_imports, scores, moderation_records, releases |
| Audit | audit_logs, security_events |

### Master indexing rules

- Unique constraints include tenant where needed (`college_id`, natural keys).
- Foreign keys enforced.
- Soft-delete only where historically required; published exam snapshots are immutable.
- Never destructively rewrite published examination package content; version instead.

## Centre database

### Purpose

Support full offline sitting: authenticate candidates, deliver items, accept answers, compute local scores, queue sync.

### Core domains (Centre)

| Domain | Examples |
|---|---|
| Local config | centre_profile, network_settings, runtime_settings |
| Trust | credentials, trusted_public_keys, package_verifications |
| Catalog cache | imported candidates, exams, sections, questions (candidate-safe views) |
| Operations | workstations, hardware_devices, attendance_records |
| Sessions | exam_sittings, candidate_sessions, answer_sheets, answer_events |
| Scoring | local_scores, marking_jobs |
| Sync | sync_checkpoints, outbox_events, inbound_receipts |
| Audit | centre_audit_logs, incident_reports |

### Isolation rules

- PostgreSQL listens on localhost / private interface only — **never exposed to candidate workstations**.
- Candidate Clients talk only to Runtime HTTP(S)/WS APIs.
- Answer keys / marking schemes stored in restricted tables not mapped to candidate-facing serializers.

## Cross-system identifier rules

| Entity | ID issuer | Notes |
|---|---|---|
| college, user, candidate, exam, question | Master | Stable UUIDs replicated downstream |
| centre | Master | Runtime stores same UUID |
| workstation | Runtime (or Manager-assisted) | UUID registered locally; reported to Master |
| candidate_session, answer_event | Runtime | UUID; idempotent upsert on Master import |
| examination_package | Master | versioned UUID + content hash + signature |

## Migration ownership

- Master: Laravel migrations.
- Centre: SQLx migrations in `centre-runtime`.
- Shared conceptual model documented here and in ER diagrams; physical schemas evolve per phase with ADRs when breaking.

## Backup posture

| DB | RPO target (initial) | Notes |
|---|---|---|
| Master | ≤ 15 min | Managed cloud backups + PITR where available |
| Centre | Continuous local + pre-exam snapshot | Answer outbox durable before ACK to client |
