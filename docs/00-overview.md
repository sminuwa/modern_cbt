# CBT Platform – Development Overview

# CBT Platform – Master Development Specification

## Revised Architecture

The platform consists of four independently managed components:

1. **Master Platform:** Laravel + Vue 3 – online college administration and examination configuration.
2. **Centre Manager:** Tauri + Rust + Vue 3 – native Windows administration application.
3. **Centre Runtime:** Rust + Axum – Windows background service responsible for local API, database, synchronization and examination operations.
4. **Candidate Client:** Tauri + Rust + Vue 3 – secure Windows examination application with camera and fingerprint integration.

The Centre Manager and Centre Runtime will be distributed together in one installation package, but will run independently. Closing the Manager must never interrupt an active examination.

# 1. Technology Stack

| Component | Technology |
|---|---|
| Master backend | **Laravel Rust** (`master/backend-rust`; see ADR-002) |
| Master frontend | Vue 3 + Tailwind (Central Core) / Inertia as Laravel Rust matures |
| Master database | PostgreSQL |
| Master background jobs | Recommended rust background jobs |
| Centre Manager | Tauri 2 + Rust + Vue 3 |
| Centre Runtime | Rust + Axum + Tokio |
| Centre database | PostgreSQL |
| Rust database layer | SQLx |
| Candidate Client | Tauri 2 + Rust + Vue 3 |
| Styling | Tailwind CSS |
| Cloud communication | REST + HTTPS |
| Centre communication | HTTPS + WebSocket |
| Local discovery | UDP broadcast / mDNS / QR |
| Documentation | OpenAPI |
| Centre OS | Windows 10/11 |
| Candidate OS | Windows 10/11 |

**Architecture principle:** Laravel owns institutional administration. The Centre Runtime owns local examination execution. The Candidate Client owns the candidate interaction environment. The Centre Manager administers the Centre Runtime.

# 2. Development Roadmap

The project is divided into 21 development phases across six stages.

## Stage A – Foundation

- Phase 01: System Architecture & Technical Specification
- Phase 02: Repository & Development Infrastructure
- Phase 03: Shared API Contracts & Security Foundation

## Stage B – Master Platform

- Phase 04: Multi-Tenant College & User Management
- Phase 05: Academic Structure & Candidate Management
- Phase 06: Question Bank Management
- Phase 07: Examination Configuration & Creation
- Phase 08: Examination Approval, Publishing & Distribution Preparation

## Stage C – Centre Infrastructure

- Phase 09: Examination Centre Registration & Management
- Phase 10: Native Centre Manager & Centre Runtime Architecture
- Phase 11: Network Configuration, LAN Discovery & Installation Management
- Phase 12: Master-to-Centre Synchronization Engine
- Phase 13: Centre Examination Operations, Workstations & Hardware Management

## Stage D – Candidate Desktop Client

- Phase 14: Native Candidate Client & Secure Examination Environment
- Phase 15: Biometric Attendance & Hardware Integration
- Phase 16: Examination Engine & Candidate Experience

## Stage E – Examination Operations

- Phase 17: Examination Monitoring & Incident Management
- Phase 18: Scoring, Results & Moderation
- Phase 19: Reporting, Analytics & Institutional Administration

## Stage F – Production Readiness

- Phase 20: Security, Quality Assurance & Load Testing
- Phase 21: Deployment, Installation & Institutional Rollout

---

---

See [phases/](./phases/) for detailed phase guides. Prefer each phase’s `*-notes.md` (and [platform-alignment-changelog.md](./platform-alignment-changelog.md)) for **what is actually shipped**; older coding-agent prompts in the phase guides may describe broader intent.

**Central Core (live UI):** [central-core-ui.md](./central-core-ui.md) — nav, Exams hub, Colleges venue/servers, terminology. Prefer that map when older phase copy disagrees.
