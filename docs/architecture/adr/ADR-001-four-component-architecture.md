# ADR-001: Four-component architecture

- Status: accepted
- Date: 2026-12-04

## Context

CBT must support cloud institutional administration and reliable on-premise exam delivery with hardware integration.

## Decision

Split the system into Master, Centre Manager, Centre Runtime, and Candidate Client with hard responsibility boundaries.

## Consequences

+ Clear ownership and independent deployability  
+ Offline exam execution isolated from cloud UX  
− More repositories/packages and contract discipline required (Phase 03)
