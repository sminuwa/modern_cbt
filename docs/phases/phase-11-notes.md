# Phase 11 Implementation Notes

## Delivered

### centre-core (`centre/crates/centre-core`)

- `network` module: NIC inventory (`if-addrs`), DHCP/static intent, validate → confirm token → apply
- Discovery beacon + `identity_fingerprint` + QR deep link (`cbt-centre://join?...`)
- Firewall plan helpers (API TCP + discovery UDP allow; PostgreSQL 5432 block)
- OS script emission (Windows `netsh` / Unix notes) without silent NIC overwrite
- `PHASE_LABEL` → `"11"`

### Centre Runtime (`centre/apps/centre-runtime`)

| Path | Auth |
|---|---|
| `GET /v1/discovery` | none |
| `GET /v1/admin/network/interfaces` | AdminBearer |
| `GET /v1/admin/network/diagnostics` | AdminBearer |
| `POST /v1/admin/network/validate` | AdminBearer |
| `POST /v1/admin/network/apply` | AdminBearer |
| `GET /v1/admin/network/plan` | AdminBearer |
| `GET /v1/admin/network/firewall` | AdminBearer |
| `GET /v1/admin/network/discovery` | AdminBearer |

- UDP discovery listener (default port **49080**, probe `CBT_DISCOVER?`)
- Applied plans persisted under `CENTRE_DATA_DIR` as `network_plan.json`
- Admin routes remain loopback-gated

### Centre Manager

- **Network** page: interface scan, DHCP/static form, validate / confirm apply, discovery fingerprint + QR, firewall scripts
- Tauri commands: `network_interfaces`, `network_diagnostics`, `network_discovery`, `network_firewall`, `network_plan`, `network_validate`, `network_apply`

### Install helpers & docs

- [`centre/installers/windows/configure-firewall.ps1`](../../centre/installers/windows/configure-firewall.ps1)
- [`centre/installers/windows/README.md`](../../centre/installers/windows/README.md)
- [`centre/docs/phase-11-network.md`](../../centre/docs/phase-11-network.md)

## Acceptance

| Criterion | How |
|---|---|
| Interfaces detected | `list_interfaces` + Manager Rescan |
| DHCP / static | Intent modes + validation |
| Confirmation required | Token from validate; apply rejects without matching token + `confirm` |
| Firewall restricted | Scripts allow API/discovery only; block 5432 |
| Workstation discovery | Manual URL, QR payload, UDP beacon |
| Identity verified | `identity_fingerprint` in beacon / Manager UI |
| Recovery | Validation + apply return recovery notes; plan stored for re-read |

## Deferred

- Full MSI/NSIS installer packaging (Phase 21 rollout)
- mDNS / local DNS advertising
- Production HTTPS / local CA for candidate→centre (Phase 14+)
- Automatic elevated apply without operator-run script (by design: explicit elevated helper)

## Tests

```bash
cargo test -p centre-core -p centre-auth
cargo check -p centre-runtime -p centre-manager
```
