# Phase 02 – Repository & Development Infrastructure

**Stage A – FOUNDATION**

> Status: `done` (scaffold completed and verified locally)

**Implementation docs:** [docs/dev-setup.md](../dev-setup.md)

---

**Objective:** Establish the codebases and development environments.

### Scope

- Initialize Laravel.
- Initialize Vue 3 applications.
- Initialize Rust workspace.
- Initialize Tauri Manager.
- Initialize Centre Runtime.
- Initialize Tauri Candidate Client.
- Configure PostgreSQL.
- Configure migrations.
- Configure CI/CD.
- Configure logging and error handling.
- Establish testing standards.

### Coding Agent Prompt

# PHASE 02 – REPOSITORY AND DEVELOPMENT INFRASTRUCTURE

Set up the complete CBT project repository based on Phase 01.

Create:

```text
master/
  backend/       # Laravel
  frontend/      # Vue 3 + TypeScript

centre/
  apps/
    centre-manager/   # Tauri + Vue 3
    centre-runtime/   # Rust + Axum
  crates/             # Shared Rust modules

client/
  # Tauri + Rust + Vue 3

shared/
  api-contracts/
  schemas/
  documentation/

infrastructure/
  docker/
  deployment/
  scripts/
  installers/
```

Configure:

- PostgreSQL development databases.
- Redis for Master queues where appropriate.
- Rust workspace.
- SQLx.
- Laravel migrations.
- Vue build tooling.
- Tauri build tooling.
- Code formatting and linting.
- Unit and integration testing.
- CI pipelines.
- Structured logging.
- Environment management.

Each application must build and run independently.

Provide complete developer setup documentation.

Do not implement business features yet.

## Phase Acceptance Criteria

- All four components have initialized project structures.
- Each component can be built independently.
- Database connections and migrations work.
- Formatting, linting and test commands are documented.
- CI executes the agreed baseline checks.
- Developer setup instructions are verified.
