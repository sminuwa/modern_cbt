# Master Laravel Rust — M6 Notes

Cutover & decommission of the PHP Master pathfinder.

## Delivered

- Central Core Vite `/api` proxy → `http://127.0.0.1:8001` (Rust Master)
- `cbt-central-core-vue3/.env.example` documents `VITE_API_BASE`
- PHP Master pathfinder removed from the repo (was briefly under `archive/laravel-php-master/`)
- README, ADR-002, ADR-011, overview, agent rules, dev-setup → Rust as canonical Master
- Makefile / `dev-check.sh` / CI Master job → `master/backend-rust`
- `/version` remains `M5` domain phase; migration status → **M6 done**
- DB: `cbt_master` (Rust schema; old PHP DB and `cbt_master_rust*` leftovers purged / renamed)
- Demo data: Rust `migrate:fresh --seed` bulk parity (candidates / questions / exams / centres)
- Rust seeder bulk parity: candidates / questions / exams / centres (~50)
- List pagination restored (`data` + PHP-shaped `meta`) for centres, candidates, exams, registrations, colleges, banks/topics, roles, users, audit, packages/queue

## Run (canonical)

```bash
export PATH="$HOME/.laravel/bin:$PATH"
cd master/backend-rust
cp .env.example .env   # first time
laravel migrate:fresh --seed
laravel serve --port=8001

cd cbt-central-core-vue3
npm install && npm run dev
```

## Out of scope

- Inertia rewrite of Central Core
- Physical rename `backend-rust` → `backend` (optional later cleanup)
- Live staging soak / shadow traffic metrics (ops)
- Replaying PHP `cbt_master` data into Rust schema

## Historical notes

Phase 04–09 and older PHP-era guides may still mention `master/backend` / `php artisan serve`. Treat those as pathfinder archaeology; runtime Master is `master/backend-rust`.
