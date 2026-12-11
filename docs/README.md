# CBT Platform Documentation

Follow these phases in order when building the platform.

**Terminology:** Exam sitters are **candidates**. Prefer that term in all docs, APIs, and UI (covers promotional staff exams and other non-enrolment sittings). The desktop exam app is **Candidate Client**.

- [Overview](./00-overview.md)
- [Central Core UI map (live nav & terminology)](./central-core-ui.md)
- [Platform ↔ docs alignment changelog](./platform-alignment-changelog.md)
- [UI standards](./ui-standards.md)
- [Architecture pack (Phase 01)](./architecture/README.md)
- [API contracts & security (Phase 03)](./contracts/README.md)
- [Future features backlog](./future-features.md)
- [Global Agent Development Rules](./99-global-agent-rules.md)

## Development Phases

### Stage A – FOUNDATION

- [Phase 01: System Architecture & Technical Specification](./phases/phase-01-system-architecture-technical-specification.md)
- [Phase 02: Repository & Development Infrastructure](./phases/phase-02-repository-development-infrastructure.md)
- [Phase 03: Shared API Contracts & Security Foundation](./phases/phase-03-shared-api-contracts-security-foundation.md)

### Stage B – MASTER PLATFORM

- [Phase 04: Multi-Tenant College & User Management](./phases/phase-04-multi-tenant-college-user-management.md)
- [Phase 05: Academic Structure & Candidate Management](./phases/phase-05-academic-structure-candidate-management.md)
- [Phase 06: Question Bank Management](./phases/phase-06-question-bank-management.md)
- [Phase 07: Examination Configuration & Creation](./phases/phase-07-examination-configuration-creation.md)
- [Phase 08: Examination Approval, Publishing & Distribution Preparation](./phases/phase-08-examination-approval-publishing-distribution-preparation.md)

### Stage C – CENTRE INFRASTRUCTURE

- [Phase 09: Examination Centre Registration & Management](./phases/phase-09-examination-centre-registration-management.md)
- [Phase 10: Native Centre Manager & Centre Runtime Architecture](./phases/phase-10-native-centre-manager-centre-runtime-architecture.md) · [notes](./phases/phase-10-notes.md)
- [Phase 11: Network Configuration, LAN Discovery & Installation Management](./phases/phase-11-network-configuration-lan-discovery-installation-management.md)
- [Phase 12: Master-to-Centre Synchronization Engine](./phases/phase-12-master-to-centre-synchronization-engine.md)
- [Phase 13: Centre Examination Operations, Workstations & Hardware Management](./phases/phase-13-centre-examination-operations-workstations-hardware-management.md)

### Stage D – CANDIDATE DESKTOP CLIENT

- [Phase 14: Native Candidate Client & Secure Examination Environment](./phases/phase-14-native-candidate-client-secure-examination-environment.md)
- [Phase 15: Biometric Attendance & Hardware Integration](./phases/phase-15-biometric-attendance-hardware-integration.md)
- [Phase 16: Examination Engine & Candidate Experience](./phases/phase-16-examination-engine-candidate-experience.md)

### Stage E – EXAMINATION OPERATIONS

- [Phase 17: Examination Monitoring & Incident Management](./phases/phase-17-examination-monitoring-incident-management.md)
- [Phase 18: Scoring, Results & Moderation](./phases/phase-18-scoring-results-moderation.md)
- [Phase 19: Reporting, Analytics & Institutional Administration](./phases/phase-19-reporting-analytics-institutional-administration.md)

### Stage F – PRODUCTION READINESS

- [Phase 20: Security, Quality Assurance & Load Testing](./phases/phase-20-security-quality-assurance-load-testing.md)
- [Phase 21: Deployment, Installation & Institutional Rollout](./phases/phase-21-deployment-installation-institutional-rollout.md)

## How to use

1. Start at Phase 01 and complete acceptance criteria before moving on.
2. Each phase file includes objective, scope, coding-agent prompt, and acceptance criteria.
3. Mark phase status from `pending` → `in-progress` → `done` as you complete work.
4. Keep the master specification at the project root as the source of truth; phase files are the working checklist.
