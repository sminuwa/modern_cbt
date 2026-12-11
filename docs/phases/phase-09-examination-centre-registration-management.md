# Phase 09 – Examination Centre Registration & Management

**Stage C – CENTRE INFRASTRUCTURE**

> Status: `done`  
> Implementation notes (authoritative for shipped behaviour): [phase-09-notes.md](./phase-09-notes.md) · V1: one college ↔ one home venue; UI on **Colleges** detail

---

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
