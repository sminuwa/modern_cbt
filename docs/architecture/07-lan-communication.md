# 7. LAN Communication Architecture

## Purpose

Define how Candidate Clients and Centre Manager communicate with Centre Runtime on the local network.

## Protocols

| Channel | Protocol | Use |
|---|---|---|
| Control/API | HTTPS (REST) | Auth, roster, exam fetch, answer submit, admin APIs |
| Realtime | WebSocket (WSS) | Heartbeats, force-submit signals, monitoring events, clock sync beats |
| Discovery | mDNS and/or UDP beacon + QR | Bootstrap Runtime location during install/provision |

## Endpoints (conceptual)

Candidate-facing (workstation auth required):

- `POST /v1/workstations/register`
- `POST /v1/sessions/login`
- `POST /v1/attendance`
- `GET  /v1/sessions/{id}/exam`
- `POST /v1/sessions/{id}/answers` (idempotent)
- `POST /v1/sessions/{id}/submit`
- `GET  /ws/v1/sessions/{id}`

Manager/admin-facing (local admin auth; not reachable with workstation tokens):

- Runtime status, sync status, network config apply, workstation list, incident tools

## Trust model on LAN

1. Runtime presents a locally issued TLS certificate (private CA or pinned cert provisioned at install).
2. Candidate Client pins Runtime certificate fingerprint distributed during provisioning (QR/config file).
3. Workstation receives a workstation credential after registration approval.
4. Candidate session token is short-lived and bound to workstation + sitting.
5. Administrative routes reject workstation credentials.

## Discovery flow

```text
1. Runtime advertises: centre_id, name, https URL, cert fingerprint, API version
2. Client scans QR or receives mDNS/UDP record
3. Operator confirms fingerprint (first trust)
4. Client stores pinned endpoint
5. Subsequent launches use pinned endpoint; discovery only for recovery
```

## Message reliability

- Answer submissions: at-least-once from Client, exactly-once effect at Runtime via idempotency keys + event UUIDs.
- Client keeps local durable draft until Runtime ACK.
- WebSocket is advisory; REST remains source of truth for answers.
- If WS drops, Client continues exam and retries REST.

## Bandwidth & scale assumptions (initial)

- Typical centre: tens to a few hundred concurrent workstations.
- Prefer incremental answer patches over full sheet rewrites.
- Runtime should shed non-critical monitoring detail under load before dropping answer intake.

## Explicit prohibitions

- No direct Candidate Client → PostgreSQL.
- No Candidate Client → Master during exam.
- No broadcast of answer keys or marking schemes on LAN.
- No unauthenticated exam content download.
