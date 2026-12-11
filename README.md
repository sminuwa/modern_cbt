# Modern CBT Platform

Distributed Computer-Based Testing platform with four components:

| Component | Stack | Path |
|---|---|---|
| Master backend | **Laravel Rust** | `master/backend-rust` |
| Master / Central UI | Vue 3 + Tailwind (CBT Central Core) | `cbt-central-core-vue3` |
| Centre Runtime | Rust + Axum + PostgreSQL | `centre/apps/centre-runtime` |
| Centre Manager | Tauri 2 + Rust + Vue 3 | `centre/apps/centre-manager` |
| Candidate Client | Tauri 2 + Rust + Vue 3 | `client` |

> PHP Master pathfinder was removed after M6; Master API is Laravel Rust only.

## Documentation

Build the product **phase by phase** using:

- [`docs/README.md`](docs/README.md) — phase index
- [`docs/central-core-ui.md`](docs/central-core-ui.md) — live Central Core nav, routes, Registration model
- [`docs/platform-alignment-changelog.md`](docs/platform-alignment-changelog.md) — docs catch-up log
- [`docs/architecture/README.md`](docs/architecture/README.md) — approved architecture pack target
- [`docs/architecture/master-laravel-rust-migration.md`](docs/architecture/master-laravel-rust-migration.md) — PHP → Rust strangler (M0–M6)
- [`docs/dev-setup.md`](docs/dev-setup.md) — developer setup
- [`docs/phases/`](docs/phases/) — one guide per phase (01–21)
- [`docs/99-global-agent-rules.md`](docs/99-global-agent-rules.md) — cross-cutting rules

The original master specification remains at:

`CBT_Platform_Master_Development_Specification.md`

## Quick start

### Master backend (Laravel Rust)

```bash
export PATH="$HOME/.laravel/bin:$PATH"
cd master/backend-rust
cp .env.example .env   # DATABASE_URL → cbt_master
laravel key:generate   # if needed by your Laravel CLI version
laravel migrate:fresh --seed
laravel serve --port=8001
```

### Master / Central UI (Vue)

```bash
cd cbt-central-core-vue3
cp .env.example .env   # optional; proxy defaults to :8001
npm install
npm run dev
```

> Canonical Master admin UI per [ADR-011](docs/architecture/adr/ADR-011-central-core-vue3-master-ui.md). Vite proxies `/api` → Rust Master on port **8001**.

### Centre Runtime

```bash
cd centre/apps/centre-runtime
cp .env.example .env
cargo run -p centre-runtime
```

### Centre Manager

```bash
cd centre/apps/centre-manager
npm install
npm run tauri dev
```

### Candidate Client

```bash
cd client
npm install
npm run tauri dev
```

## Common checks

```bash
cargo check --workspace
cargo test --workspace
cd master/backend-rust && cargo test --test api
cd master/frontend && npm run build
cd centre/apps/centre-manager && npm run build
cd client && npm run build
```

## Repository layout

```text
cbt-central-core-vue3/   # Master / Central System UI (canonical)
master/
  backend-rust/          # Laravel Rust Master Platform API
  frontend/              # superseded scaffold (see ADR-011)
centre/
  apps/
    centre-manager/   # Tauri 2 + Vue 3 admin shell
    centre-runtime/   # Rust + Axum service
  crates/
    cbt-common/
client/              # Tauri 2 + Vue 3 candidate shell
shared/
  api-contracts/
  schemas/
  documentation/
infrastructure/
docs/
```

## License

Proprietary — all rights reserved unless otherwise noted.
