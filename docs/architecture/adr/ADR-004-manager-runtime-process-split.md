# ADR-004: Centre Manager and Runtime are separate processes

- Status: accepted
- Date: 2026-12-04

## Context

Operators may close admin UIs; exams must continue.

## Decision

Ship Manager and Runtime together but run independently. Runtime is a Windows service. Manager never hosts authoritative exam state.

## Consequences

+ Exam continuity when UI closes  
+ Clear admin vs execution privilege separation  
− Requires local control API and careful installer design
