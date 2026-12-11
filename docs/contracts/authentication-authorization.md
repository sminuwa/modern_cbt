# Authentication & Authorization Contracts

## Actors

| Actor | Authenticates to | Credential | Typical scopes |
|---|---|---|---|
| Master user | Master | Session / Sanctum-style token (Phase 04+) | role + college scoped permissions |
| Centre Runtime | Master | Centre client_id/secret → Bearer | `packages:pull`, `roster:pull`, `results:push`, `events:push`, `heartbeat` |
| Centre Manager operator | Runtime admin API | Local admin token | runtime config, monitoring, incidents |
| Workstation | Runtime | Workstation token | register/login bootstrap |
| Candidate session | Runtime | Short-lived session token | `exam:read`, `answers:write`, `attendance:write`, `submit` |

## Centre credentials

- Issued by Master during centre activation (one-time secret display).
- Stored encrypted at Runtime; secret not re-fetchable from Master.
- Revocable and rotatable (`credentials:rotate` scope).
- Schema: `shared/schemas/v1/auth/centre-credentials.json`

## Workstation credentials

- Issued by Runtime after registration (pending → approved).
- Bound to `centre_id` + `workstation_id`.
- Cannot call Master; cannot call Runtime admin routes.
- Schema: `shared/schemas/v1/auth/workstation-credentials.json`

## Candidate sessions

- Created after candidate auth (+ biometric policy when required).
- Bound to workstation + sitting.
- Expire on submit / admin force-end / timeout.
- Schema: `shared/schemas/v1/auth/candidate-session.json`

## Authorization matrix (Runtime)

| Action | Workstation | Candidate session | Local admin |
|---|---|---|---|
| Register workstation | bootstrap | no | yes |
| Candidate login | yes | no | no |
| Fetch candidate exam view | no | yes | no |
| Submit answers | no | yes | no |
| Fetch answer keys | **never** | **never** | **never via API** (internal marking only) |
| Change network config | no | no | yes |
| Force submit / incidents | no | no | yes |

## Master authorization (preview for Phase 04+)

- RBAC scoped by `college_id`
- Platform super-admin outside college scope
- Centre-facing tokens never receive lecturer/admin UI permissions
