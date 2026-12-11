# ADR-007: Signed examination packages

- Status: accepted
- Date: 2026-12-04

## Context

Centres must not accept tampered exam content. Distribution may be staged/copied.

## Decision

Master publishes versioned packages with content hash and asymmetric signature. Runtime verifies before materialization.

## Consequences

+ Tamper evidence and trust bootstrapping  
+ Supports commercial multi-college distribution  
− Key management and rotation procedures required
