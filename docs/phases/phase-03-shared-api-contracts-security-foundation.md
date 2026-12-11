# Phase 03 – Shared API Contracts & Security Foundation

**Stage A – FOUNDATION**

> Status: `done`

**Contracts pack:** [docs/contracts/README.md](../contracts/README.md) · [shared/api-contracts](../../shared/api-contracts) · [shared/schemas/v1](../../shared/schemas/v1)

---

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
