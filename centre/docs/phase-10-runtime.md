# Phase 10 — Centre Runtime & Manager

## Process model

| Process | Role |
|---|---|
| **Centre Runtime** (`centre-runtime`) | Windows service / background API. Owns PostgreSQL, local REST, future WebSocket/exam ops. |
| **Centre Manager** (`centre-manager`) | Tauri admin UI. Diagnoses Runtime via authenticated localhost HTTP. |

Closing the Manager **must never** stop the Runtime or disconnect exam sessions.

## Runtime CLI

```bash
centre-runtime run          # foreground (macOS/Linux/dev; default)
centre-runtime service      # Windows SCM entrypoint
centre-runtime install      # register Auto-start Windows service
centre-runtime uninstall
centre-runtime status
```

Windows recovery (after install):

```bat
sc failure CBTCentreRuntime reset= 86400 actions= restart/5000/restart/15000/restart/30000
```

## Local endpoints

| Method | Path | Auth | Purpose |
|---|---|---|---|
| GET | `/health`, `/v1/health` | none | Liveness |
| GET | `/status`, `/v1/status` | none | Public status |
| GET | `/v1/ready` | none | DB readiness (503 if DB down) |
| GET | `/admin/runtime`, `/v1/admin/runtime` | AdminBearer | Manager diagnostics |

Default bind: `127.0.0.1:9080`. PostgreSQL must be loopback unless `REQUIRE_LOOPBACK_DB=false`.

## Manager ↔ Runtime

Manager reads `CENTRE_RUNTIME_URL` + `CENTRE_ADMIN_TOKEN` (same value as Runtime `ADMIN_TOKEN`) and calls:

- `runtime_health` / `runtime_status` / `runtime_ready` / `runtime_admin` Tauri commands

## Crates (Phase 10)

| Crate | Role |
|---|---|
| `centre-core` | Config, status DTOs, loopback DB policy |
| `centre-auth` | AdminBearer extractor |
| `cbt-common` | Shared EntityId / package / sync shapes |

Domain crates from the phase tree (`centre-exam`, `centre-sync`, …) are introduced as later phases need them; see phase notes.

## Acceptance checklist

1. Manager launches (Tauri).
2. Runtime runs independently (`run` or Windows service).
3. Close Manager → Runtime health still OK.
4. Windows: service Auto + recovery → survives reboot.
5. `/v1/health` and `/v1/ready` work.
6. Manager Overview shows Runtime/DB diagnose (or clear error).
