# Phase 04 – Multi-Tenant College & User Management

**Stage B – MASTER PLATFORM**

> Status: `done`

**Notes:** [phase-04-notes.md](./phase-04-notes.md)

---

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
