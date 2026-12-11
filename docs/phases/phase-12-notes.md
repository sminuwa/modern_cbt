# Phase 12 Implementation Notes

**Aligned:** 2026-12-09 · Master `backend-rust` centre-sync · Runtime `centre-sync` crate · Manager Exams sync

## Delivered

### Dual-path network auto-detect (Phase 11 gap close)

- Runtime classifies **internet** (default-route uplink) vs **CBT LAN** (private student NIC)
- Discovery / QR advertise the CBT LAN address via `preferred_lan_api_host`
- Manager Network + Sync show both paths from Runtime diagnostics / sync status

### Master M2M (`/api/v1/centre-sync/*`)

Auth: HTTP Basic with active `CentreServer` `client_id` / `client_secret` (no Sanctum).

| Path | Purpose |
|---|---|
| `GET /centre-sync/me` | Resolved centre + server + college (Manager “Cloud centre” confirm) |
| `GET /centre-sync/signing-key` | Ed25519 public key |
| `GET /centre-sync/manifest?since=` | Incremental envelopes for **ready** packages (+ auths) |
| `GET /centre-sync/packages/{id}` | Signed package bundle |
| `GET /centre-sync/packages/{id}/roster` | Exam registrations for local roster replace |
| `POST /centre-sync/packages/{id}/ack` | Ack pull; increments `pull_count`; may stamp `distributed_at` |
| `POST /centre-sync/events` | Idempotent centre→master events (attendance/results payloads stored) |

**Download-day rule:** a package is offered/downloadable only when the exam’s `starts_at` calendar day is **today**, and not after `ends_at`. Unpublished / withdrawn packages (`status != ready`) leave the feed.

Master **Exams** list surfaces Pulls (acks) and Pushes (inbound events) for operators.

### `centre-sync` crate + Runtime

- Signed package verify (Ed25519 + SHA-256)
- Pull: manifest → download → verify → store; roster fetch → local replace; ack Master
- Reconcile offered packages (ensure missing, drop stale from offer set)
- Outbound queue with retry + dead-letter; push + Master ack
- Offline-safe: unreachable Master returns errors without wiping local authoritative data

| Path | Auth |
|---|---|
| `GET /v1/admin/sync/status` | AdminBearer |
| `POST /v1/admin/sync/pull` | AdminBearer |
| `POST /v1/admin/sync/push` | AdminBearer |
| `GET /v1/admin/sync/packages` | AdminBearer |
| `GET /v1/admin/sync/outbound` | AdminBearer |
| `POST /v1/admin/sync/outbound/{id}/retry` | AdminBearer |
| `GET /v1/admin/sync/history` | AdminBearer |
| `PUT/GET/DELETE /v1/admin/sync/credentials` | AdminBearer |

Env / credentials file: `MASTER_BASE_URL`, `CENTRE_CLIENT_ID`, `CENTRE_CLIENT_SECRET`, `SYNC_DATA_DIR`

### Centre Manager

- **Connect to Master** / Link panel — confirm cloud centre via `/me`
- **Download exams** (pull) / **Send results** (push)
- Verified packages, outbound/DLQ retry, sync status + path diagnostics

## Ownership

- Master owns packages, authorizations, config; unpublish withdraws packages from the feed
- Centre retains outbound events until Master acks
- Stale centre state does not overwrite Master rows

## Deferred / partial

- Full candidate/enrolment delta feeds beyond package + roster + authorization envelopes
- Automatic background sync scheduler
- mTLS between Master and centre
- HTTP Range resume helper exists; primary pull path uses full JSON package download
- Master does not yet process inbound events into Results UI (Phase 18)

## Tests

```bash
cargo test -p centre-sync -p centre-core
cargo check -p centre-runtime -p centre-manager
cd master/backend-rust && cargo check
```

Operator guide: [centre/docs/phase-12-sync.md](../../centre/docs/phase-12-sync.md)
