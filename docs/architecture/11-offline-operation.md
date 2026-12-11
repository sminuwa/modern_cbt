# 11. Offline Operation Specification

## Definition

A centre is **offline** when Runtime cannot reach Master. Examinations must continue for the full planned window using local data only.

## What must work offline

- Workstation registration against Runtime (LAN).
- Candidate authentication and attendance.
- Exam delivery and navigation.
- Answer save/submit to Runtime.
- Local scoring (when configured for objective items).
- Incident logging.
- Manager monitoring of Runtime/workstations.

## What may pause offline

- Pulling new publications from Master.
- Pushing results/attendance to Master.
- Cloud credential rotation that requires Master round-trip.
- Institutional reporting on Master.

## Data preload requirements (before sitting)

Runtime must have successfully imported and verified:

1. Examination package(s) for the sitting.
2. Candidate roster slice.
3. Timing/policy configuration.
4. Trusted public keys for package verification (already local).

Manager must surface a **Ready checklist** before allowing “open sitting”.

## Client durability

- Candidate Client writes answer drafts to encrypted local storage immediately.
- On Runtime ACK, mark draft as acknowledged; retain until sitting sealed.
- On Client crash/restart: restore drafts and reconcile with Runtime.
- Never discard an acknowledged submission.

## Runtime durability

- Answer events persisted to PostgreSQL before ACK.
- Outbox events queued for later cloud sync.
- Service auto-restarts after reboot; sitting state recovers from DB.
- In-progress sessions remain resumable on same workstation unless incident transfer occurs.

## Reconnect behavior

When Master connectivity returns:

1. Drain outbox in order per stream.
2. Advance checkpoints.
3. Pull any urgent revocations.
4. Report sync status to Manager.
5. Do not mutate sealed local answers silently.

## Explicit anti-patterns

- Blocking exam UI on cloud calls.
- Trusting Client clock for “time up”.
- Requiring Master approval mid-sitting for ordinary answer saves.
- Deleting local exam data automatically before sync confirmation + retention policy.
