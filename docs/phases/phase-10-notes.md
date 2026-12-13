# Phase 10 Implementation Notes

## Delivered

### Centre Runtime (`centre/apps/centre-runtime`)

- Modular Axum server: config, state, health/ready/status, admin overview
- Graceful shutdown (Ctrl+C / SIGTERM)
- CLI: `run` | `service` | `install` | `uninstall` | `status`
- Windows SCM integration behind `cfg(windows)` (`CBTCentreRuntime`, Auto start)
- Non-Windows install/uninstall/status stubs for local development
- Loopback PostgreSQL policy (`REQUIRE_LOOPBACK_DB`)
- AdminBearer auth via `centre-auth` (`ADMIN_TOKEN`)
- Soft reject of non-loopback peers on `/admin/*` when ConnectInfo present
- Crates: `centre-core`, `centre-auth` (+ existing `cbt-common`)

### Centre Manager (`centre/apps/centre-manager`)

- Dashboard shell: Overview + Runtime diagnostics; placeholders for network/workstations/exams/hardware/sync/logs/backup
- UI refresh: IBM Plex type, navy/azure operate shell aligned with Central Core, status tiles + fact grid, quieter raw JSON
- Tauri commands call Runtime HTTP (`runtime_health`, `runtime_status`, `runtime_ready`, `runtime_admin`)
- Explicit product note: closing Manager never stops Runtime

### Docs

- [`centre/docs/phase-10-runtime.md`](../../centre/docs/phase-10-runtime.md)

## Endpoints

| Path | Auth |
|---|---|
| `GET /health`, `/v1/health` | none |
| `GET /status`, `/v1/status` | none |
| `GET /v1/ready` | none (503 if DB down) |
| `GET /admin/runtime`, `/v1/admin/runtime` | AdminBearer |

## Run (dev)

```bash
# Terminal A — Runtime (requires local Postgres + DATABASE_URL)
cd centre/apps/centre-runtime
cp .env.example .env   # if needed
cargo run -p centre-runtime -- run

# Terminal B — Manager
cd centre/apps/centre-manager
cp .env.example .env
npm install
npm run tauri dev
```

Smoke: hit `http://127.0.0.1:9080/v1/health`, open Manager Overview, quit Manager, health still OK.

## Windows production notes

```bat
centre-runtime install
sc failure CBTCentreRuntime reset= 86400 actions= restart/5000/restart/15000/restart/30000
sc start CBTCentreRuntime
```

## Deferred (later phases)

- Full domain crates (`centre-exam`, `centre-sync`, …) as features land
- LAN candidate APIs / WebSocket / TLS (Phases 11–16)
- Workstation registration UI, sync dashboard (backup controls shipped as ops-only V1 — see [centre-backup-notes.md](./centre-backup-notes.md))
- Installer packaging (`centre/installers/`) MSI/NSIS

## Tests

```bash
cargo test -p centre-core -p centre-auth
cargo check -p centre-runtime -p centre-manager
```
