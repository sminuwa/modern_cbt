# Developer Setup

## Prerequisites

| Tool | Notes |
|---|---|
| Laravel CLI | `~/.laravel/bin` on `PATH` ([Laravel Rust](https://github.com/laravel/rust-framework)) |
| Node.js 22+ | npm included |
| Rust stable | ≥ 1.99; rustfmt + clippy (`rustup component add rustfmt clippy`) |
| PostgreSQL 16+ | local Homebrew or Docker |
| Redis 7+ | local Homebrew or Docker |
| Tauri system deps | See [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for desktop builds |

Optional: Docker Desktop for `infrastructure/docker/docker-compose.yml`.

## Clone & install

```bash
cd "Modern CBT"
make setup
```

Or manually:

```bash
export PATH="$HOME/.laravel/bin:$PATH"
cd master/backend-rust && cp -n .env.example .env
cd ../../cbt-central-core-vue3 && npm install
cd ../master/frontend && npm install
cd ../../centre/apps/centre-manager && npm install
cd ../../../client && npm install
cp centre/apps/centre-runtime/.env.example centre/apps/centre-runtime/.env
```

## Databases

### Local Homebrew (this machine)

Databases already expected:

- `cbt_master` — Laravel Rust Master (canonical)
- `cbt_centre` — Centre Runtime

Create if missing:

```bash
psql -d postgres -c "CREATE DATABASE cbt_master;"
psql -d postgres -c "CREATE DATABASE cbt_centre;"
```

> Seed Master with `cd master/backend-rust && laravel migrate:fresh --seed`.

### Docker alternative

```bash
make docker-up
# Postgres / Redis per compose file — set DATABASE_URL in master/backend-rust/.env
```

Update `.env` files accordingly when using Docker credentials.

## Run components independently

### Master backend (Laravel Rust)

```bash
export PATH="$HOME/.laravel/bin:$PATH"
cd master/backend-rust
cp .env.example .env   # first time
laravel migrate:fresh --seed
laravel serve --port=8001
```

Demo logins (after seed): `admin@cbt.local` / `password`

### Master / Central UI (Vue)

Canonical admin UI: `cbt-central-core-vue3` ([ADR-011](./architecture/adr/ADR-011-central-core-vue3-master-ui.md)).

```bash
cd cbt-central-core-vue3
npm run dev            # proxies /api → http://127.0.0.1:8001
```

### Centre Runtime (Rust)

```bash
cd centre/apps/centre-runtime
cp .env.example .env
cargo run -p centre-runtime
# health: http://127.0.0.1:9080/health
```

### Centre Manager (Tauri)

```bash
cd centre/apps/centre-manager
npm install
npm run tauri dev
```

### Candidate Client (Tauri)

```bash
cd client
npm install
npm run tauri dev
```

## Format / lint / test

| Area | Format | Lint | Test |
|---|---|---|---|
| Rust workspace | `cargo fmt --all` | `cargo clippy --workspace --all-targets` | `cargo test --workspace` |
| Master API | — | — | `cd master/backend-rust && cargo test --test api` |
| Vue apps | editor / prettier later | `npm run lint` / `npm run build` | TBD |

Shortcut: `make ci-local`

## Logging

- Master (Laravel Rust): `LOG_CHANNEL` / `LOG_LEVEL` in `.env`
- Centre Runtime: JSON structured logs via `tracing-subscriber` (`RUST_LOG`)
- Tauri apps: use `tracing` / console during scaffold

## Environment files

| App | File |
|---|---|
| Master | `master/backend-rust/.env` |
| Central Core | `cbt-central-core-vue3/.env` (optional; see `.env.example`) |
| Centre Runtime | `centre/apps/centre-runtime/.env` |

Never commit secrets. `.env` is gitignored.

## Acceptance map

| Criterion | How verified |
|---|---|
| Four components initialized | `master/backend-rust`, `cbt-central-core-vue3`, `centre/apps/*`, `client/` |
| Build independently | commands above |
| DB + migrations | `laravel migrate` + Runtime SQLx on boot |
| Format/lint/test documented | this file + `Makefile` |
| CI baseline | `.github/workflows/ci.yml` |
