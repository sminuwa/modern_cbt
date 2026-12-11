# ADR-005: Offline-first examination centres

- Status: accepted
- Date: 2026-12-04

## Context

Exam venues often have unreliable internet. Integrity cannot depend on Master availability mid-sitting.

## Decision

Require package/roster preload; Runtime is system of record during the sitting; cloud sync is asynchronous via outbox.

## Consequences

+ Reliable sittings  
+ Clear Ready checklist before open  
− Pre-exam operational discipline required; sync reconciliation complexity
