# Master Laravel Rust — M0 Notes

Scaffold + health/auth/tenant spike for the PHP → Laravel Rust port.

## Location

`master/backend-rust/` — **excluded** from the root Cargo workspace (edition 2024 / own deps).

## Delivered

- Laravel Rust 0.2 app (`laravel new … --rust`)
- `laravel-sanctum` (postgres) for Bearer tokens compatible with Central Core
- API prefix `/api/v1`
- Endpoints:
  - `GET /api/v1/health`
  - `GET /api/v1/version`
  - `GET /api/v1/contract/error-example`
  - `POST /api/v1/auth/login` → `{ data: { token, token_type, user } }`
  - `GET /api/v1/auth/me`, `POST /api/v1/auth/logout` (Sanctum)
  - `GET /api/v1/colleges`, `GET /api/v1/colleges/{college}`
- `X-College-Id` must match `{college}` when both present (422 `tenant_mismatch`)
- Users extended: `uuid`, `is_platform_admin`, `status`
- Colleges table (core columns)
- DB: `cbt_master_rust` (dedicated during strangler; PHP keeps `cbt_master`)
- Feature tests: `cargo test --test api` (4 passing)

## Run

```bash
export PATH="$HOME/.laravel/bin:$PATH"   # Laravel CLI 0.5+ (not Composer installer)
createdb cbt_master_rust                 # once
cd master/backend-rust
cp .env.example .env && laravel key:generate   # if needed
laravel migrate
laravel db:seed
laravel serve --port=8001
```

Seed login: `admin@cbt.local` / `password`

Point a Central Core **dev** profile at `http://127.0.0.1:8001/api` for login smoke (memberships empty until M1).

## Next (M1)

Roles, permissions, college memberships, audit log, full `/auth/me` colleges payload.
