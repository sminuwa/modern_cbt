# Master Laravel Rust — M1 Notes

Platform core parity: RBAC, memberships, audit, enriched `/auth/me`.

## Delivered

- Tables: `departments`, `courses` (FK stubs), `college_user`, `permissions`, `roles`, `permission_role`, `college_user_role`, `audit_logs`
- Models + relationships for memberships / roles / permissions
- RBAC helpers (`permission_slugs_for_college`, `require_permission`, `me_colleges_payload`)
- `POST /auth/login` writes `audit_logs` (`auth.login`)
- `GET /auth/me` returns `colleges[]` with `roles` + `permissions`
- `GET /permissions`
- `GET /colleges/{college}/roles`
- `GET /colleges/{college}/users` (requires `users.manage`)
- `GET /colleges/{college}/audit-logs`
- Seed: all system permissions/roles + admin@cbt.local as FCT college-admin
- Tests: **5 passing** (`cargo test --test api`)

## Run

```bash
export PATH="$HOME/.laravel/bin:$PATH"
cd master/backend-rust
laravel migrate:fresh --seed
laravel serve --port=8001
```

Login: `admin@cbt.local` / `password` — `/auth/me` should list FCT with college-admin permissions.

## Next (M2)

Academic structure + candidates + registrations + eligibility.
