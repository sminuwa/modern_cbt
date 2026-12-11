# ADR-002: Master Platform is Laravel Rust + Vue 3

- Status: accepted (amended 2026-12-06; PHP pathfinder decommissioned in M6)
- Date: 2026-12-04

## Context

Master needs multi-tenant admin, workflows, reporting, and rapid web delivery. The product intent is **Laravel Rust** (Laravel’s Rust framework: Axum/Tokio-based, Laravel conventions, queues, auth, models, Inertia).

A Laravel PHP application was used as a **pathfinder** (M0–M5 strangler) to prove multi-tenant APIs, RBAC, academic/candidate/exam/centre domains, and Central Core integration. That tree was deleted after M6 cutover; Master is Laravel Rust only.

## Decision

1. **Master backend:** **Laravel Rust** at `master/backend-rust`.
2. **Admin UI:** Vue 3 + Tailwind via **CBT Central Core** (`cbt-central-core-vue3`); Inertia remains an option as Laravel Rust apps mature.
3. **PHP pathfinder:** removed — do not resurrect as Master.
4. Centre Runtime stays independent Rust/Axum for on-site exam execution (not replaced by Master).

## Consequences

+ Master aligns with the master specification (`Laravel Rust`) and shares a Rust culture with Runtime/clients  
+ Laravel conventions (routing, validation, queues, auth) without PHP runtime  
− Laravel Rust is beta; expect API churn until stable  
− Build times are heavier than PHP; CI must account for that
