# Phase 20 – Security, Quality Assurance & Load Testing

**Stage F – PRODUCTION READINESS**

> Status: `done` (lite — see [phase-20-notes.md](./phase-20-notes.md))

---

**Objective:** Validate the entire ecosystem under realistic examination conditions.

### Security Testing

- Tenant isolation.
- Authentication bypass.
- Unauthorized examination access.
- Answer-key exposure.
- Package tampering.
- Credential theft.
- Privilege escalation.
- API abuse.
- Desktop application tampering.
- Biometric exposure.
- Audit manipulation.

### Load Testing

Test:

- 100 simultaneous candidates.
- 500 simultaneous candidates.
- 1,000 concurrent candidates distributed across centres.
- Rapid answer submissions.
- Simultaneous examination starts.
- Simultaneous submissions.
- Large synchronization batches.

### Failure Testing

- Internet disconnection.
- Centre Runtime restart.
- Windows restart.
- Candidate application crash.
- Database interruption.
- Workstation disconnection.
- Interrupted downloads.
- Duplicate submissions.

### Coding Agent Prompt

# PHASE 20 – SECURITY, QUALITY ASSURANCE AND LOAD TESTING

Perform comprehensive security and production-readiness testing across all four components.

## Security

Test:

- Tenant isolation.
- Authentication.
- Authorization.
- Centre credentials.
- Workstation credentials.
- Package signatures.
- Data encryption.
- Biometric privacy.
- Desktop security.
- Audit integrity.
- Privilege escalation.
- Sensitive data exposure.

## Load Testing

Simulate:

- 100 concurrent candidates.
- 500 concurrent candidates.
- 1,000 candidates distributed across multiple centres.
- High-frequency answer submissions.
- Concurrent examination starts.
- Concurrent submissions.
- Large synchronization batches.

Measure:

- Latency.
- Throughput.
- CPU.
- Memory.
- Database load.
- Network utilization.
- Queue latency.
- Error rates.

Use representative hardware and realistic question sizes.

## Failure Testing

Simulate:

- Internet disconnection.
- Centre Runtime crash.
- Windows restart.
- PostgreSQL interruption.
- Candidate Client crash.
- Network cable disconnection.
- Duplicate requests.
- Interrupted synchronization.

Verify that no acknowledged answer submission is lost.

## Recovery

Test:

- Centre database backups. *(V1 ops-only shipped — see [centre-backup-notes.md](./centre-backup-notes.md); full PITR / offsite still deferred.)*
- Restoration.
- Service recovery.
- Submission reconciliation.
- Synchronization recovery.
- Standby server recovery where supported.

## Deliverables

Produce:

- Security assessment.
- Automated test reports.
- Load-test reports.
- Failure-recovery reports.
- Performance benchmarks.
- Remediation records.
- Production-readiness assessment.

Do not approve production release while critical security or data-integrity defects remain.

## Phase Acceptance Criteria

- Security tests pass or all critical findings are remediated.
- Load tests meet agreed performance targets.
- Failure scenarios are tested.
- Backup restoration is demonstrated.
- No acknowledged answer submission is lost in tested failure scenarios.
- Production-readiness findings are documented.
