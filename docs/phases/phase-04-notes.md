# Phase 04 Implementation Notes

**Aligned:** 2026-12-09 · Master = `master/backend-rust` · UI = `cbt-central-core-vue3`

## Delivered

- Multi-tenant `colleges` with branding/settings JSON; college create provisions home venue + primary server (Phase 09)
- Users with platform admin flag + college memberships
- RBAC: permissions, system roles (college-admin, registrar, hod, examination-officer, lecturer); platform admin bypasses college permission checks
- Department/course-scoped role assignments
- Audit log for sensitive actions (`college.created`, `college.updated`, `user.assigned`, `auth.login`)
- Token auth APIs under `/api/v1` (Laravel Rust Sanctum-style)
- Central Core UI: login, **Colleges** (platform), Users / Roles / Permissions / Scope
- Automated tenant isolation + scoped authorization tests

## Demo accounts

| Email | Password | Role |
|---|---|---|
| `admin@cbt.local` | `password` | Platform admin |
| `college.admin@fct.local` | `password` | College admin (FCT) |
| `lecturer@fct.local` | `password` | Lecturer (scoped to CSC / CSC101) |

## Run

```bash
cd master/backend-rust
laravel serve --host=127.0.0.1 --port=8001

cd cbt-central-core-vue3
npm run dev -- --port 5174
```

Sign in via Central Core, open **Colleges** / **Users**.

## Tenant safety

- Tenant context is set from route model / trusted `X-College-Id` only after membership or platform-admin check.
- Client-supplied college IDs never grant access alone.
- Candidate-safe / answer-key rules unchanged from Phase 03.
