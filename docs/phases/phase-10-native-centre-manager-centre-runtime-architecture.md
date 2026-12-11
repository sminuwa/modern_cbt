# Phase 10 – Native Centre Manager & Centre Runtime Architecture

**Stage C – CENTRE INFRASTRUCTURE**

> Status: `done`

Implementation notes: [phase-10-notes.md](./phase-10-notes.md) · Runtime guide: [centre/docs/phase-10-runtime.md](../../centre/docs/phase-10-runtime.md)

---

**Objective:** Build the Centre Server as a native Windows product.

This phase replaces the former browser-based Centre Server administration approach.

### Component A: Centre Manager

Technology: Tauri 2 + Rust + Vue 3.

Responsibilities:

- Native administration interface.
- Centre activation.
- Network settings.
- Server status.
- Runtime controls.
- Database health.
- Workstation management.
- Hardware diagnostics.
- Synchronization monitoring.
- Backup management.
- Centre configuration.

### Component B: Centre Runtime

Technology: Rust + Axum + Tokio + SQLx.

Responsibilities:

- Windows background service.
- Local API.
- WebSocket service.
- PostgreSQL.
- Authentication.
- Examination execution.
- Answer persistence.
- Attendance.
- Scoring.
- Synchronization.
- Workstation communication.

### Project Structure

```text
centre/
│
├── apps/
│   ├── centre-manager/
│   │   ├── src/
│   │   └── src-tauri/
│   │
│   └── centre-runtime/
│       └── src/
│
├── crates/
│   ├── centre-core/
│   ├── centre-api/
│   ├── centre-auth/
│   ├── centre-database/
│   ├── centre-sync/
│   ├── centre-exam/
│   ├── centre-attendance/
│   ├── centre-scoring/
│   ├── centre-network/
│   ├── centre-workstations/
│   ├── centre-hardware/
│   └── centre-audit/
│
├── migrations/
├── installers/
└── docs/
```

### Coding Agent Prompt

# PHASE 10 – NATIVE CENTRE MANAGER AND CENTRE RUNTIME

Build the Centre Server as a native Windows desktop administration application backed by an independent Rust background service.

## A. CENTRE MANAGER

Technology:

- Tauri 2.
- Rust.
- Vue 3.
- TypeScript.
- Tailwind CSS.

Implement:

- Centre dashboard.
- Centre activation.
- Server status.
- Runtime status.
- Database status.
- Network configuration interface.
- Workstation management.
- Examination management.
- Hardware diagnostics.
- Synchronization dashboard.
- Logs and diagnostics.
- Backup controls.

## B. CENTRE RUNTIME

Technology:

- Rust.
- Axum.
- Tokio.
- SQLx.
- PostgreSQL.

Implement:

- Windows background service.
- Local REST API.
- WebSocket server.
- Authentication.
- Database integration.
- Background processing.
- Health endpoints.
- Graceful shutdown.
- Structured logging.
- Local service configuration.

The Runtime must operate independently of the Manager.

Closing the Manager must never stop the Runtime or disconnect active examination sessions.

The Manager must communicate with the Runtime through an authenticated local IPC mechanism or protected localhost API.

Never expose administrative service controls to candidate workstations.

## Windows Service

Implement:

- Automatic startup.
- Recovery after service failure.
- Graceful shutdown.
- Service health monitoring.
- Controlled restart.
- Database readiness checks.

## Database

Initialize and manage the local PostgreSQL database through a controlled installer and service setup.

Do not expose PostgreSQL directly to the LAN.

## Acceptance Criteria

Demonstrate:

1. Centre Manager launches successfully.
2. Centre Runtime runs as a Windows service.
3. Manager can close without stopping Runtime.
4. Runtime automatically starts after Windows restart.
5. Local health endpoints work.
6. Manager can diagnose Runtime and database failures.

Provide complete source code, tests and documentation.

## Phase Acceptance Criteria

- Centre Manager and Runtime are separate processes.
- Runtime runs as a Windows service.
- Manager can close without affecting the Runtime.
- Runtime recovers after Windows restart.
- PostgreSQL is not exposed to candidate workstations.
- Local administration communication is authenticated.
