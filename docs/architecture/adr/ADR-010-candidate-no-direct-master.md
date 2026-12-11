# ADR-010: Candidate Client does not call Master during examinations

- Status: accepted
- Date: 2026-12-04

## Context

Candidate PCs are less trusted and may be offline. Direct cloud calls risk key leakage paths and brittle sittings.

## Decision

Candidate Client communicates only with Centre Runtime on the LAN during exam operations. Master interactions are Runtime-mediated.

## Consequences

+ Stronger boundary around keys and admin APIs  
+ Offline-friendly  
− Runtime becomes critical path (by design)
