# 1. System Architecture

## Purpose

Define the distributed Computer-Based Testing (CBT) platform as four independently managed components with clear boundaries, data ownership, and communication paths.

## High-level view

```text
                         INTERNET (HTTPS / REST)
  ┌────────────────────────────────────────────────────────────┐
  │                     MASTER PLATFORM                        │
  │              Laravel API + Vue 3 Admin UI                  │
  │         Multi-tenant colleges, exams, results              │
  │                    PostgreSQL (cloud)                      │
  └───────────────────────────┬────────────────────────────────┘
                              │
              Signed sync packages / credentials / results
                              │
  ┌───────────────────────────▼────────────────────────────────┐
  │                    EXAMINATION CENTRE (LAN)                │
  │                                                            │
  │  ┌────────────────────┐     ┌────────────────────────────┐ │
  │  │  CENTRE MANAGER    │     │     CENTRE RUNTIME         │ │
  │  │  Tauri + Vue 3     │────▶│  Rust + Axum service       │ │
  │  │  Admin desktop     │     │  Local PostgreSQL          │ │
  │  └────────────────────┘     │  Offline-capable exam ops  │ │
  │                             └─────────────┬──────────────┘ │
  │                                           │ HTTPS + WS     │
  │                     ┌─────────────────────┼─────────────┐  │
  │                     ▼                     ▼             ▼  │
  │              Candidate Client         Candidate Client   ...   │
  │              Tauri + Vue 3          (secure exam UI)       │
  └────────────────────────────────────────────────────────────┘
```

## Components

### 1. Master Platform

- **Role:** Institutional source of truth for administration and examination configuration.
- **Stack:** Laravel (API/backend) + Vue 3 admin UI (`cbt-central-core-vue3`) + PostgreSQL + Redis (queues where appropriate).
- **UI:** CBT Central Core dashboard is the canonical Central System UI ([ADR-011](./adr/ADR-011-central-core-vue3-master-ui.md)).
- **Owns:** Colleges/tenants, users/roles, academic structure, candidates (roster), question banks, examination definitions, approval/publishing, centre registry, aggregated results, audit of cloud actions.
- **Does not own:** Live exam session execution, local attendance capture, per-workstation hardware state.

### 2. Centre Manager

- **Role:** Native Windows administration UI for a single centre installation.
- **Stack:** Tauri 2 + Rust + Vue 3.
- **Owns:** Operator-facing centre configuration UX, network setup wizards, runtime start/stop/status views, workstation/hardware diagnostics views, sync progress monitoring.
- **Critical rule:** Closing Manager must never stop Runtime or interrupt an active examination.

### 3. Centre Runtime

- **Role:** Always-on Windows background service that executes examinations locally.
- **Stack:** Rust + Axum + Tokio + PostgreSQL (local) + SQLx.
- **Owns:** Local exam packages, candidate auth at centre, attendance, workstation sessions, answer intake, local scoring where configured, outbound sync queues, LAN APIs for Candidate Clients.
- **Critical rule:** Must operate without internet for the full examination window.

### 4. Candidate Client

- **Role:** Secure examination workstation application.
- **Stack:** Tauri 2 + Rust + Vue 3.
- **Owns:** Workstation registration UX, candidate login/attendance capture UI, locked-down exam interface, local answer draft persistence, submission to Runtime.
- **Does not receive:** Answer keys, full question-bank write access, administrative APIs.

## Architectural principles

1. **Boundary integrity** — Laravel administers; Runtime executes; Client presents; Manager administers Runtime.
2. **Offline-first at centres** — Examination integrity must not depend on cloud availability during the sitting.
3. **Least privilege** — Candidate Client and workstations never reach administrative or key-bearing APIs.
4. **Signed packages** — Exam content distributed from Master to Runtime is signed and verified.
5. **Idempotent sync** — All Master↔Runtime exchanges use UUIDs and idempotency keys.
6. **Tenant isolation** — Multi-college data is isolated at Master; commercial centres may host exams for multiple colleges under explicit assignment.
7. **Process isolation at centre** — Manager UI process ≠ Runtime service process.

## Multi-tenant & centre models

### College (tenant)

A college is the primary tenant on Master. Users, academic structure, question banks, and institutional results are scoped to a college.

### College-owned centres

A college may operate one or more examination centres. Those centres are registered to the college and primarily receive that college’s exams.

### Commercial centres

A commercial centre is an independent facility that can be assigned exams from multiple colleges. Assignments are explicit per examination publication. Local Runtime stores only packages and candidates required for assigned sittings.

## Examination lifecycle (summary)

```text
Draft → Review → Approved → Published → Distributed → Ready
  → Attendance → In Progress → Submitted → Local Scoring
  → Synced to Master → Moderated → Released
```

Detailed state machine: see [06-cloud-synchronization.md](./06-cloud-synchronization.md) and Stage B/E phase docs.

## Communication summary

| Path | Transport | Purpose |
|---|---|---|
| Admin browser → Master | HTTPS | Institutional administration |
| Runtime → Master | HTTPS REST | Registration, pull packages, push results/events |
| Manager → Runtime | Localhost HTTPS / named pipe (prefer HTTPS loopback) | Admin control plane |
| Candidate Client → Runtime | LAN HTTPS + WebSocket | Auth, exam delivery, answers, monitoring heartbeats |
| Discovery | UDP broadcast / mDNS / QR | Find Runtime on LAN during provisioning |

## Data ownership summary

| Data | System of record |
|---|---|
| College, users, roles, academic structure | Master |
| Question bank & exam definitions | Master |
| Centre registry & credentials | Master (issued), Runtime (holds active secrets) |
| Live session, answers in flight | Centre Runtime |
| Workstation hardware status | Centre Runtime (+ Manager views) |
| Biometric templates | Centre Runtime (local); Master may hold enrollment refs only if approved later |
| Final institutional results | Master (after sync + moderation) |

## Non-goals for Phase 01

- No feature implementation
- No final OpenAPI schemas (Phase 03)
- No production installer packaging (Phase 21)
