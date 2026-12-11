# Phase 11 — Network, discovery & install helpers

## Runtime APIs

| Method | Path | Auth | Purpose |
|---|---|---|---|
| GET | `/v1/discovery` | none | Public beacon for manual/QR join |
| GET | `/v1/admin/network/interfaces` | AdminBearer | NIC inventory |
| GET | `/v1/admin/network/diagnostics` | AdminBearer | Interfaces + DNS/gateway hints |
| POST | `/v1/admin/network/validate` | AdminBearer | Validate intent; return confirmation token |
| POST | `/v1/admin/network/apply` | AdminBearer | Persist plan + OS/firewall scripts (`confirm` + token) |
| GET | `/v1/admin/network/plan` | AdminBearer | Last saved plan |
| GET | `/v1/admin/network/firewall` | AdminBearer | Firewall script bundle |
| GET | `/v1/admin/network/discovery` | AdminBearer | Beacon + QR payload + probe |

UDP discovery listens on `DISCOVERY_UDP_PORT` (default **49080**). Probe: `CBT_DISCOVER?`.

## Security rules

- Network changes require validate → confirm → apply; no silent NIC overwrite.
- PostgreSQL stays loopback; firewall helpers block TCP/5432 inbound.
- Discovery responses carry a non-secret `identity_fingerprint` for operator verification.
- Admin network routes remain localhost-only (same loopback middleware as other admin APIs).

## Env

| Variable | Default |
|---|---|
| `CENTRE_NAME` | `CBT Examination Centre` |
| `DISCOVERY_ENABLED` | `true` |
| `DISCOVERY_UDP_PORT` | `49080` |
| `CENTRE_DATA_DIR` | `./data` (stores `network_plan.json`) |

## Manager

**Network** page: interface list, DHCP/static intent form, validate/confirm, discovery fingerprint/QR, firewall scripts.
