# 3. Component Diagrams

Renderable Mermaid sources live in [`diagrams/`](./diagrams/). ASCII versions below are the same views for quick reading in plain text.

## 3.1 Master Platform internals

```text
┌──────────────────────────────────────────────────────────────┐
│ Master Frontend (Vue 3 + TS + Tailwind)                      │
│  College Admin · Exam Officers · Lecturers · Super Admin     │
└────────────────────────────┬─────────────────────────────────┘
                             │ HTTPS / JSON API
┌────────────────────────────▼─────────────────────────────────┐
│ Laravel Application                                          │
│  AuthN/Z · Tenancy · Academic · QBank · Exams · Centres      │
│  Publishing · Results · Reporting · Audit                    │
│  Jobs (queues) · Package signer · Notification hooks         │
└───────┬───────────────────────────────┬──────────────────────┘
        │                               │
        ▼                               ▼
 PostgreSQL (cloud)                  Redis (queues/cache)
```

## 3.2 Centre installation internals

```text
┌─────────────────────────┐
│ Centre Manager (Tauri)  │
│  Vue UI + Rust commands │
└───────────┬─────────────┘
            │ loopback control API
            │ (auth: local admin token)
┌───────────▼─────────────────────────────────────────┐
│ Centre Runtime (Windows Service)                    │
│  Axum HTTPS API  ·  WebSocket hub  ·  Sync worker   │
│  Exam engine     ·  Attendance     ·  Scoring       │
│  Hardware adapter layer (camera/fingerprint)        │
└───────┬───────────────────────────────┬─────────────┘
        │                               │
        ▼                               ▼
 Local PostgreSQL                 Secure local storage
 (sessions, answers,              (creds, package blobs,
  workstations, queues)            signing keys material)
```

## 3.3 Candidate Client internals

```text
┌──────────────────────────────────────────┐
│ Candidate Client (Tauri)                   │
│  Vue exam UI                             │
│  Rust: secure storage, device bridges,   │
│        network client, watchdog hooks    │
└───────────────┬──────────────────────────┘
                │ LAN HTTPS + WebSocket
                ▼
         Centre Runtime
```

## 3.4 Trust boundaries

```text
[Public Internet] ──► Master (authenticated institutional users)
                         ▲
                         │ mutual TLS or token+TLS; signed packages
                         │
[Centre DMZ/LAN] ──► Runtime ◄── Manager (local admins only)
                         ▲
                         │ workstation credentials + session tokens
                         │
                   Candidate Clients (kiosk/workstation users)
```

## 3.5 Shared artifacts

```text
shared/
  api-contracts/   # OpenAPI (Phase 03)
  schemas/         # JSON Schema for packages/events
  documentation/   # human docs
```

Rust crates (`cbt-common`) hold shared types used by Manager, Runtime, and Candidate Client. Laravel validates against the same published contracts.
