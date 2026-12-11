# CBT PLATFORM – GLOBAL AGENT DEVELOPMENT RULES

You are contributing to a distributed, multi-tenant Computer-Based Testing platform.

## 1. Architecture

The platform consists of four components:

- Master: **Laravel Rust** at `master/backend-rust` + Vue 3 (Central Core). The PHP pathfinder was removed after M6.
- Centre Manager: Tauri + Rust + Vue 3.
- Centre Runtime: Rust + Axum + PostgreSQL.
- Candidate Client: Tauri + Rust + Vue 3.

Maintain the responsibility boundaries.

Do not introduce unapproved architectural changes.

## 1a. Terminology

Use **candidate** for anyone who sits a CBT (enrolled learners, staff promotional exams, applicants, external sitters). Do not use “student” in new docs, APIs, UI copy, schema, or agent prompts. The people registry is `candidates` / `candidate_number`. The exam-hall desktop app is **Candidate Client**.

Central Core labels: **Candidates**, **Registration** (modes course|event|open), **Exams** (not Examination List). Candidates is its own menu — not under Academic. Prefer [central-core-ui.md](./central-core-ui.md) when docs disagree with older phase copy.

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
