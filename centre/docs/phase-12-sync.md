# Phase 12 — Master↔Centre synchronization

## Dual network paths

| Path | Role |
|---|---|
| Internet / uplink | Default route; used to reach Master for pull/push |
| CBT LAN | Private RFC1918 NIC preferred for student discovery |

Runtime advertises the CBT LAN IP in `/v1/discovery` and QR payloads. Sync status includes both paths plus Master reachability.

## Centre credentials

Activate a centre server in Master (Phase 09) and set on Runtime:

```env
MASTER_BASE_URL=http://127.0.0.1:8001
CENTRE_CLIENT_ID=ctr_...
CENTRE_CLIENT_SECRET=...
```

## Confirm the right cloud centre

Manager → **Exams sync** → **Connect to Master** shows **Cloud centre** (`code — name`) and **This server on Master** from `GET /api/v1/centre-sync/me`. Operators must confirm this matches the examination centre registered in Master before pull/push. The local **Hall name** (`CENTRE_NAME`) is LAN-only and is not the Master centre record.

## Download window (Master)

Master only offers packages with status `ready` whose examination **`starts_at` is today** (calendar day). After **`ends_at`**, downloads stop. **Unpublish** on Master withdraws packages (`withdrawn`) so they leave the centre feed; already-pulled local copies remain until reconciled/removed operationally.

Pull also fetches each package **roster** from Master and replaces the local exam roster.

## Operator flow

1. Ensure internet path can reach Master (lab or production).
2. Manager → **Exams sync** → confirm **Cloud centre** is correct.
3. **Download exams** (pull from Master) on the exam’s start day.
4. Verify packages show `verified` and fingerprints match; confirm roster landed.
5. Move/operate on CBT LAN; discovery shows LAN IP and hall name for student PCs.
6. When online again, **Send results** flushes outbound events; inspect dead-letter and Retry if needed.

## Offline

Pull/push against an unreachable Master return structured errors without mutating local authoritative data. Runtime continues serving the exam LAN.
