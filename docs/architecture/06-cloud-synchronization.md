# 6. Cloud Synchronization Architecture

## Goals

- Distribute signed examination packages from Master → Centre Runtime.
- Upload attendance, answers, scores, incidents, and health from Runtime → Master.
- Remain correct under retries, partial failure, and prolonged offline periods.

## Sync directions

### Downstream (Master → Runtime)

| Artifact | Trigger | Notes |
|---|---|---|
| Centre credentials / rotation | Registration / revoke | Short-lived refresh where possible |
| Examination package | Publication + assignment | Signed, versioned, content-hashed |
| Candidate roster slice | Pre-exam window | Only assigned sitting candidates |
| Policy/config updates | Admin change | Network policies, timing rules |
| Revocation lists | Security event | Invalidate packages/creds |

### Upstream (Runtime → Master)

| Artifact | Trigger | Notes |
|---|---|---|
| Heartbeats / health | Periodic when online | Non-blocking |
| Attendance records | Continuous / end-of-batch | Idempotent UUID |
| Answer sheets / events | Continuous preferred | Checkpointed |
| Local scores | After marking job | Recomputable from answers if needed |
| Incidents / audits | On event | Severity tagged |
| Workstation inventory | On change | |

## Package model

```text
examination_package
  id (UUID)
  exam_id
  version
  manifest (JSON)
  content_blob (encrypted at rest on centre)
  content_sha256
  signature (Master private key)
  created_at
```

Runtime verification steps:

1. Check assignment applies to this centre.
2. Verify signature against trusted Master public key.
3. Verify content hash.
4. Store package + verification record.
5. Materialize candidate-safe projections (no keys in candidate API models).

## Outbox pattern (Runtime)

All upstream business events are written to `outbox_events` in the **same DB transaction** as the domain change.

Worker loop:

1. Claim pending outbox rows.
2. POST to Master with `Idempotency-Key`.
3. On 2xx → mark delivered + store receipt id.
4. On retryable error → exponential backoff.
5. On permanent auth failure → alert Manager; stop sensitive pulls until re-auth.

## Checkpoints

`sync_checkpoints` store high-water marks per stream (`answers`, `attendance`, `incidents`). Reconnect resumes from checkpoint, not from full resend, while still allowing Master to request re-drive by UUID set.

## Conflict rules

| Conflict | Resolution |
|---|---|
| Duplicate event UUID | Master ignores; returns prior receipt |
| Package version skew | Higher semver/version wins after signature check; old kept for audit |
| Score vs re-upload answers | Answers authoritative; Master may recompute |
| Clock skew | Server/Runtime logical timestamps; **do not trust workstation clocks for deadlines** |

## Online vs offline

- Sync is best-effort during exam.
- Exam continues fully offline.
- When connectivity returns, Runtime drains outbox before claiming “fully synced”.
- Manager shows sync lag and last successful checkpoint.

## Security controls

- TLS for all cloud calls.
- Centre credential scoped to centre_id + permissions.
- Credentials revocable from Master.
- Packages signed; optional payload encryption for sensitive sections.
- No candidate workstation credentials usable against Master.
