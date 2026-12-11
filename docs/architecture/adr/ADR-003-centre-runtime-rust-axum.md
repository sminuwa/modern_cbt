# ADR-003: Centre Runtime is Rust + Axum + PostgreSQL

- Status: accepted
- Date: 2026-12-04

## Context

Centre execution needs a long-running Windows service, high concurrency over LAN, and strong reliability for answers.

## Decision

Implement Centre Runtime in Rust using Axum/Tokio with local PostgreSQL via SQLx.

## Consequences

+ Performance, safety, single static service binary  
+ Shared Rust types with Tauri apps  
− Steeper hiring/tooling bar; requires solid ops docs
