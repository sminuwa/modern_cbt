# Phase 20 — Security & QA Checklist (lite)

Use before institutional pilot. Mark each item pass/fail with date and tester.

## Tenant & auth
- [ ] College A users cannot list college B results (`X-College-Id` mismatch → denied)
- [ ] Unauthenticated `/results`, `/reports/*` → 401
- [ ] User without `results.view` cannot open reports/export
- [ ] Sanctum token revoked after logout / password change

## Examination integrity
- [ ] Centre cannot pull packages outside download window
- [ ] Package signature verification rejects tampered payloads
- [ ] Answer keys not exposed on candidate client APIs
- [ ] Re-submit after approved/published result is skipped (already_finalized)

## Centre / desktop
- [ ] Admin Runtime endpoints refused from non-loopback without token
- [ ] Candidate session cannot call admin routes
- [ ] Webcam attendance does not upload raw video off-centre (V1 local strip only)

## Failure modes (manual)
- [ ] Pull while Cloud offline → clear Manager error; local exams retained
- [ ] Runtime restart mid-exam → candidates can resume / reconnect
- [ ] Duplicate submission events → one result per exam+candidate
- [ ] Interrupted package download → retry succeeds without corrupt roster

## Load (smoke)
- [ ] Run `scripts/phase20-smoke.sh` against local Master
- [ ] Manual hall: ≥10 concurrent clients answering without Runtime stall
- [ ] Record wall-clock for 50 rapid answer POSTs (baseline for later k6)

## Audit
- [ ] Approve/publish actions leave audit trail (where audit logging enabled)
- [ ] Sync history visible in Centre Manager Reports
