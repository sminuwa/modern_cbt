# 14. Deployment Architecture

## Environments

| Environment | Purpose |
|---|---|
| Local dev | SQLite/Postgres + simulated hardware |
| Staging | Cloud Master + sample centre VMs |
| Production Master | HA-capable cloud deployment |
| Production Centre | Windows 10/11 lab hosts |

## Master topology

```text
Internet
   │
Load balancer / TLS termination
   │
Laravel app instances
   │
PostgreSQL primary (+ replica)
Redis
Object storage (media/packages) optional
```

- Horizontal app scaling behind LB.
- Background workers for packaging, distribution, imports.
- Secrets via environment/secret manager — never in git.

## Centre topology

```text
Windows host (or small server)
├── Centre Runtime (service)
├── Local PostgreSQL
├── Centre Manager (desktop, operators)
└── Optional: dedicated sync uplink

Candidate workstations (N)
└── Candidate Client
```

Recommended: Runtime on a dedicated centre server machine; Manager on that host or admin PC; Clients on exam PCs.

## Packaging

| Package | Contents |
|---|---|
| Centre installer | Runtime service + Manager + migrations + default config |
| Candidate Client installer | Tauri app + device adapter plugins as licensed |
| Master release | Container or VM image / standard Laravel deploy pipeline |

## Configuration management

- Master: `.env` / platform secrets + per-college settings in DB.
- Centre: encrypted config store + Manager UX; export/import allowed for support with redaction.
- Clients: pinned Runtime endpoint + cert fingerprint.

## Update channels

- Master independent release cadence.
- Centre package versioned; Runtime refuses incompatible Client major versions for live sittings.
- Migrations run on install/upgrade with backup preamble.

## Observability

- Master: app logs, metrics, error tracking.
- Runtime: local structured logs + optional upstream health.
- No raw biometric/PII in central logs by default.

## Institutional rollout (architectural)

1. Provision college tenant on Master.
2. Register centre(s).
3. Install centre package; activate credentials.
4. Configure LAN; verify Ready checklist.
5. Install Candidate Clients; pin Runtime.
6. Dry-run sitting with simulated/live hardware.
7. Production sitting; sync; moderate; release.
