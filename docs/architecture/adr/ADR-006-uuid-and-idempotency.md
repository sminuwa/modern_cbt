# ADR-006: UUIDs and idempotent synchronization

- Status: accepted
- Date: 2026-12-04

## Context

Distributed retries will duplicate messages. Centres and Master must converge safely.

## Decision

Use UUIDs for distributed entities/events and require Idempotency-Key semantics on sync APIs. Prefer outbox + checkpoints.

## Consequences

+ Safe retries and reconnects  
+ Easier conflict diagnosis  
− Slightly larger keys; discipline in all writers
