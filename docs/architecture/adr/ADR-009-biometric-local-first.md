# ADR-009: Biometrics are local-first

- Status: accepted
- Date: 2026-12-04

## Context

Fingerprint/camera data is highly sensitive and vendor-specific.

## Decision

Keep templates and raw samples centre-local by default. Use adapter interfaces + simulators. Sync to Master only under a future dedicated ADR/legal basis.

## Consequences

+ Lower central breach blast radius  
+ Works offline  
− Cross-centre biometric portability not available by default
