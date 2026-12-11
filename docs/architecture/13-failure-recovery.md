# 13. Failure Recovery Architecture

## Failure domains

| Domain | Examples | Recovery posture |
|---|---|---|
| Master cloud | outage, DB failover | Centres continue offline; sync later |
| Centre Runtime process | crash, reboot | Auto-restart service; restore sessions from DB |
| Centre PostgreSQL | corruption/disk | Restore from backup/snapshot; may halt new sittings |
| Manager app | crash | No impact on Runtime/exams |
| Candidate Client | crash, power loss | Restore drafts; reattach session |
| LAN partition | switch failure | Exam stops only if Client↔Runtime severed; mitigate with stable cabling/VLAN |
| Hardware device | fingerprint fail | Fallback attendance workflow |
| Sync auth | revoked credentials | Exam local continues; cloud sync alerts |

## Runtime recovery checklist

1. Service manager restarts Runtime.
2. Re-open DB connections.
3. Reload active sittings and in-progress sessions.
4. Resume outbox worker.
5. Re-advertise discovery if enabled.
6. Clients reconnect with session tokens or re-auth policy.

## Candidate Client recovery

1. On launch, detect unfinished sitting locally.
2. Reconnect to pinned Runtime.
3. Reconcile draft answers vs server sheet.
4. Resume UI at last known position if policy allows.
5. If workstation binding mismatch → incident flow.

## Answer safety guarantees

- **Persist-before-ACK** at Runtime.
- **Idempotent retries** from Client.
- **Append-only answer events** to reconstruct sheet.
- **No silent drop** of acknowledged events during compaction.

## Incident-driven recovery

| Incident | Typical action |
|---|---|
| Dead workstation | Transfer session to new workstation (admin) |
| Candidate authenticity dispute | Freeze session; capture incident; escalate |
| Package verification failure | Block sitting open; re-pull package when online |
| Suspected tampering | Revoke workstation credential; quarantine logs |

## RTO/RPO initial targets

| Scenario | RTO | RPO |
|---|---|---|
| Runtime process crash mid-exam | ≤ 2 minutes | 0 for ACKed answers |
| Client crash | ≤ 1 minute | drafts local; ≤ last ACK |
| Master outage | n/a to exam | sync delayed |
| Centre DB loss without backup | unacceptable | mitigate with pre-exam backups |

## Chaos / test expectations (later phases)

- Kill Runtime during submit storm.
- Disconnect Master for full mock exam.
- Restart Client mid-item.
- Replay duplicate idempotency keys.
