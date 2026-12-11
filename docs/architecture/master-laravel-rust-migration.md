# Master Platform: Laravel PHP → Laravel Rust Migration Plan

**Goal:** Move Master API from Laravel PHP (`master/backend`) to **Laravel Rust** for throughput, latency, and lower CPU/memory — without breaking Central Core or shared OpenAPI contracts.

**Status:** M6 done (cutover); PHP Master pathfinder removed  

**Amends:** [ADR-002](./adr/ADR-002-master-laravel-vue.md)  
**Driver:** speed / cost / Rust stack alignment with Centre Runtime  
**Notes:** [M0](../phases/master-laravel-rust-m0-notes.md) · [M1](../phases/master-laravel-rust-m1-notes.md) · [M2](../phases/master-laravel-rust-m2-notes.md) · [M3](../phases/master-laravel-rust-m3-notes.md) · [M4](../phases/master-laravel-rust-m4-notes.md) · [M5](../phases/master-laravel-rust-m5-notes.md) · [M6](../phases/master-laravel-rust-m6-notes.md)

---

## 1. Principles

1. **Contract-first.** `/api/v1/*` shapes stay as in [`master-v1.yaml`](../../shared/api-contracts/openapi/master-v1.yaml) + Central Core clients. Port behaviour, not invent a new API.
2. **Same database.** Reuse the existing PostgreSQL schema (and migrations history as a baseline). Prefer Laravel Rust migrations that **match** current tables; do not redesign the domain for the rewrite.
3. **Strangler, not big bang.** Stand up Laravel Rust beside PHP; cut routes over by domain until PHP can be retired.
4. **Central Core stays Vue SPA** for now (Sanctum/token JSON API). Inertia is optional later — not a blocker for the speed win.
5. **Freeze PHP feature growth** once the Rust scaffold is green: bugfixes only on PHP; new Master features land on Rust (or dual-implemented briefly).
6. **Centre work continues in parallel** (Phase 11+). Master port is its own track.

---

## 2. Current surface (PHP pathfinder)

| Area | Approx. size |
|---|---|
| API routes | ~157 lines in `routes/api.php` (`/api/v1`) |
| Controllers | 15 under `Api/V1` |
| Domain models | ~35 |
| Services | Academic/exam/question/registration/centre/workflow/signer |
| Feature tests | Tenant, roles, academic, questions, exams, workflow, centres |
| Auth | Sanctum + `X-College-Id` tenant middleware |
| UI consumer | `cbt-central-core-vue3` |

Domains already proven in PHP (port order follows this):

1. Health / contracts / auth / colleges / users / RBAC / audit  
2. Academic structure + candidates + registrations + eligibility  
3. Question bank  
4. Examinations + workflow + packages (signing)  
5. Centres + servers  

---

## 3. Target layout

```text
master/
  backend/              # Laravel PHP — freeze → archive after cutover
  backend-rust/         # NEW Laravel Rust app (or rename to backend/ at end)
cbt-central-core-vue3/  # unchanged consumer; point API URL when ready
shared/api-contracts/   # source of truth for parity tests
```

Recommended app name during migration: **`master/backend-rust`**.  
Final rename: replace `master/backend` (or keep `backend` as symlink to Rust binary deploy).

Workspace: add Laravel Rust crate(s) to root `Cargo.toml` **or** keep as a standalone Cargo project under `master/backend-rust` (Laravel Rust CLI may prefer its own package layout — follow official scaffold).

---

## 4. Phased cutover

### M0 — Discovery & scaffold ✅

- Laravel CLI (`~/.laravel/bin`) + `master/backend-rust` (workspace `exclude`).
- DB: **`cbt_master`** (Rust owns the canonical Master database after M6).
- `GET /api/v1/health`, version, contract error example.
- Sanctum Bearer login/me/logout (`laravel-sanctum`).
- `X-College-Id` vs `{college}` tenant check; colleges list/show.
- Feature tests green (`cargo test --test api`).

**Exit:** health + auth login/me smoke — ready for Central Core login against port 8001 (memberships still empty).

### M1 — Platform core (Phase 04 parity) ✅

- Auth login / logout / me (me includes colleges + roles + permissions)
- Colleges list/show
- Roles + permissions catalog; college users list (`users.manage`)
- Audit log write on login + college audit list
- Tenant `X-College-Id` check; membership/permission gates

**Exit:** `/auth/me` membership payload + roles/users/audit endpoints green in tests. Remaining: role/user **create** APIs, assignments write, college CRUD write (thin gaps OK for Central Core read path).

### M2 — Academic & candidates (Phase 05 parity) ✅

Port:

- Faculties, departments, programmes, courses, sessions, levels (+ schools/semesters as today)  
- Candidates list/show/store (CSV import / patch deferred)  
- Registrations (`course` \| `event` \| `open`) + bulk  
- Eligibility (mode filters; exam-derived deferred to M4)  
- Lecturer assignments deferred (table present)

**Exit:** Academic overview + candidates + registrations + eligibility green on Rust (`cargo test --test api`).

### M3 — Question bank (Phase 06 parity) ✅

Port:

- Banks, topics, questions CRUD  
- Versioning + review workflow  
- Candidate-safe projections  
- Import/export + media upload deferred  

**Exit:** Questions UI core on Rust; keys never leak on `candidate_safe` routes (`cargo test --test api`).

### M4 — Examinations & packages (Phase 07–08 parity) ✅

Port:

- Exam drafts, sections, items, pools, preview, submit  
- Workflow (approval path + direct publish flag)  
- Publish + **signed packages** (Ed25519 `PackageSigner` parity)  
- Approval queue + packages list  

**Exit:** Exams / queue / packages core on Rust (`cargo test --test api`); distribute + centres deferred to M5.

### M5 — Centres (Phase 09 parity) ✅

Port:

- Centres lifecycle, college authorizations  
- Servers activate / heartbeat / revoke  

**Exit:** Institutions → Examination Centres on Rust (`cargo test --test api`).

### M6 — Cutover & decommission ✅

- Central Core Vite proxy / `VITE_API_BASE` → Rust Master (`:8001`).  
- PHP Master pathfinder removed from the repo after cutover.  
- README, ADR-002, agent rules updated (pathfinder language removed).  
- Makefile / CI / `dev-check.sh` → `master/backend-rust`.  
- Optional: Inertia experiment — **out of scope** for speed migration.  
- Ops soak / rename `backend-rust` → `backend` — optional follow-ups.

---

## 5. Compatibility strategy

| Concern | Approach |
|---|---|
| URL prefix | Keep `/api/v1` |
| JSON errors | Same `ApiErrorBody` (`code`, `message`, `request_id`, `details`) |
| Auth header | `Authorization: Bearer …` — implement token model compatible with Central Core storage |
| Tenant | `X-College-Id` must match `{college}` (422 on mismatch) — already hardened in PHP |
| Pagination / filters | Match current query params Central Core sends |
| Legacy aliases | Keep `/course-registrations` → registrations |
| IDs | Keep UUIDs / existing PK types — no ID rewrite |
| Seeders | Port Demo/FCT seeders so `migrate:fresh --seed` style exists in Rust |

**Parity harness (recommended):** a small black-box test suite (Rust or Node) that hits OpenAPI paths against PHP **or** Rust with the same fixtures — switch `BASE_URL` to prove equivalence before each domain cutover.

---

## 6. What not to rewrite

- **Central Core Vue app** — only change API base URL / env.  
- **Centre Runtime / Manager** — already Rust; continue Phase 11+.  
- **Candidate Client** — unchanged.  
- **Domain redesign** — no “while we’re here” schema churn unless required by Laravel Rust migrations.  
- **Full Inertia migration** — defer; speed comes from the API binary, not from collapsing the SPA.

---

## 7. Risks & mitigations

| Risk | Mitigation |
|---|---|
| Laravel Rust still **beta** (API churn) | Pin framework version; M0 spike auth/ORM/upload early; budget rework |
| Sanctum ≠ Laravel Rust auth 1:1 | Spike tokens in M0; adapt Central Core once if header/cookie model differs |
| Package signing subtlety | Extract signer into shared Rust crate; golden-vector tests vs PHP signatures |
| Long compile times | Incremental CI cache; don’t block centre CI on Master Rust cold builds |
| Dual-running two Masters | Domain cutover + feature freeze on PHP; one writer DB |
| Feature pressure during port | Explicit: new Master features only on Rust after M0 |

---

## 8. Parallel tracks

```text
Track A — Master Laravel Rust port (M0→M6)
Track B — Centre Phase 11+ (network, sync, …)
Track C — Docs / OpenAPI keep-alive
```

Do **not** stall centre delivery on Master rewrite. Central Core can keep talking to PHP until each domain’s Rust exit criteria pass.

---

## 9. Suggested first implementation slice (when approved)

1. Scaffold `master/backend-rust` with Laravel Rust.  
2. Health + structured errors.  
3. Auth login/me + Sanctum-compatible bearer.  
4. Tenant middleware + colleges list.  
5. Point a **dev** Central Core profile at Rust for login-only smoke.  
6. Contract test: health + login vs OpenAPI.

---

## 10. Success metrics

- p95 API latency and CPU/RSS vs PHP baseline on same hardware (login, candidate list, question list, exam show).  
- 100% of Central Core **implemented** screens working against Rust.  
- Feature tests / contract suite green.  
- PHP Master no longer deployed.

---

## Decision record (defaults)

| Decision | Default |
|---|---|
| Strategy | Strangler by domain (M0–M6) |
| App path | `master/backend-rust` (PHP pathfinder removed) |
| DB | `cbt_master` (Rust migrations authoritative) |
| UI | Keep Central Core SPA |
| Signing | Ed25519 in Master (`package_signer`) |
| PHP after M6 | Removed from repo — do not resurrect |
