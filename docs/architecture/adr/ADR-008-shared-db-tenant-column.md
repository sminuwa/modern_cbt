# ADR-008: Shared-schema multi-tenancy on Master

- Status: accepted
- Date: 2026-12-04

## Context

Platform hosts many colleges. Schema-per-tenant increases ops cost early.

## Decision

Use shared PostgreSQL schema with `college_id` scoping and enforced authorization policies. Revisit only if isolation/compliance demands change.

## Consequences

+ Simpler migrations and reporting  
+ Faster early delivery  
− Strict policy testing required to prevent cross-tenant leaks
