# 12. Biometric Security Specification

## Scope

Fingerprint (primary) and camera capture (attendance / presence / optional proctoring stills) at Candidate Client, mediated by Centre Runtime policy.

## Principles

1. **Minimize** — collect only what attendance policy requires.
2. **Locality** — prefer centre-local template storage for exam-day matching.
3. **No secrecy theater** — biometrics are identifiers, not passwords; combine with exam credentials.
4. **Vendor abstraction** — adapters behind a stable interface.
5. **Auditability** — record match attempts/outcomes without storing raw samples in logs.

## Data classes

| Data | Sensitivity | Storage |
|---|---|---|
| Raw fingerprint image/sample | Highest | Ephemeral memory; discard after template extract |
| Biometric template | High | Encrypted at rest on Centre DB/secure store |
| Match score / pass-fail | Medium | Attendance record |
| Camera still | High | Encrypted; retention-limited |
| Device serial / driver info | Low | Workstation inventory |

## Enrollment vs verification

### Enrollment (pre-exam or onsite)

- Performed under supervised centre process.
- Template bound to `candidate_id` / candidate identity from Master roster.
- Re-enrollment requires admin privilege + audit.

### Verification (exam attendance)

- Candidate presents credential + biometric.
- Runtime (or Client adapter under Runtime policy) returns match decision.
- Failures: limited retries, then fallback workflow (manual override with dual-control where configured).

## API boundary

Candidate Client may capture samples via local adapter but **matching policy and authoritative attendance record** are owned by Runtime.

Raw biometric payloads are not synced to Master by default. If institutional policy later requires central templates, that must be a separate ADR with legal basis and encryption controls.

## Access control

- Candidate APIs cannot download other candidates’ templates.
- Admin export of biometric data is denied by default.
- Secure erase supports retention expiry and centre decommissioning.

## Development & test

- `SimulatedFingerprintAdapter` and `SimulatedCameraAdapter` required.
- CI never depends on physical SDKs.
- Production builds include only licensed vendor bridges configured for the deployment.
