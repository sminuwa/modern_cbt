# Phase 17 Implementation Notes

**Aligned:** 2026-12-12 · Centre Runtime incidents + Manager monitoring (V1)

## Delivered

- Runtime table `exam_incidents` + admin APIs to list / create / resolve
- Ops overview counters: `open_incidents`, `candidates_writing`, `completed_today`
- WebSocket events `incident.created` / `incident.resolved` on `/v1/ws/ops`
- Centre Manager **Examinations → Incidents** tab: log category + description (+ optional candidate), list, resolve
- Overview metrics for open incidents, candidates writing, completed today

## Categories (V1)

`workstation_disconnected` · `client_closed` · `camera_unavailable` · `exam_interrupted` · `assistance_requested` · `unauthorized_activity` · `other`

Fingerprint-failed is **not** required for V1.

## Follow-on (2026-12-12)

- **Master Live Monitoring V1:** `GET .../monitoring/overview|centres|activity`; Central Core **Live Monitoring** view (45s poll). Aggregates heartbeats + inbound sync + results — not Runtime WebSocket fidelity.

## Deferred

- Master Incidents page (hall incidents remain on Centre Manager until inbound sync)
- Automatic incident classification / misconduct workflows
- Evidence capture UX beyond optional `evidence_uri`
- Invigilator permission split from results moderation
- Runtime→Master live WebSocket for writing/workstation state

## Status

**Phase 17: done** for V1 centre monitoring + incidents; Master Live Monitoring V1 shipped as follow-on.
