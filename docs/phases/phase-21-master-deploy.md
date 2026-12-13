# Phase 21 — Master deployment (lite)

Target: Linux host with PostgreSQL. Stack: Laravel Rust Master + Central Core Vue static assets.

## Prerequisites
- Ubuntu 22.04+ (or equivalent)
- PostgreSQL 15+
- Nginx (or Caddy)
- TLS certificate
- Rust toolchain / release binary of `backend-rust`

## Database
```bash
createdb cbt_master
export DATABASE_URL=postgres://USER:PASS@127.0.0.1:5432/cbt_master
cd master/backend-rust
laravel migrate
# seed roles/permissions as required
```

## App process
```bash
export DATABASE_URL=...
export APP_ENV=production
# APP_KEY / Sanctum secrets per project .env.example
laravel serve --host=127.0.0.1 --port=8001
# Prefer systemd unit wrapping the release binary instead of `serve` in production
```

## Nginx sketch
- Terminate TLS on `:443`
- Proxy `/api/` → `127.0.0.1:8001`
- Serve Central Core `dist/` as SPA fallback

## Frontend
```bash
cd cbt-central-core-vue3
npm ci && npm run build
# point Nginx root at dist/
# set VITE_API_BASE at build time to https://master.example/api/v1
```

## Ops
- Nightly `pg_dump` of `cbt_master`
- Rotate centre server secrets from Colleges → servers UI
- Monitor disk for package blobs / logs under `storage/`
