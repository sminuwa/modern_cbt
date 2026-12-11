# Phase 14 – Native Candidate Client & Secure Examination Environment

**Stage D – CANDIDATE DESKTOP CLIENT**

> Status: `in_progress` (shell + Runtime candidate APIs shipped; see [phase-14-notes.md](./phase-14-notes.md))  
> Full exam-engine polish continues in Phase 16; biometrics in Phase 15; production MSI in Phase 21.

---

**Objective:** Build the desktop application installed on every examination workstation.

**Technology:** Tauri 2 + Rust + Vue 3 + TypeScript.

### Features

- Application startup.
- Workstation registration.
- Centre Server discovery.
- Centre identity verification.
- Candidate login.
- Examination eligibility.
- Examination instructions.
- Examination interface.
- Local answer queue.
- Automatic answer saving.
- Submission.
- Session termination.

### Security

- Windows kiosk mode.
- Restricted navigation.
- Developer tools restrictions.
- Clipboard restrictions.
- Unauthorized application switching restrictions.
- Application lifecycle monitoring.
- Crash recovery.
- Secure local storage.

The application should integrate with Windows Assigned Access and application control policies. Tauri alone cannot guarantee complete operating-system lockdown.

### Coding Agent Prompt

# PHASE 14 – NATIVE CANDIDATE CLIENT AND SECURE EXAMINATION ENVIRONMENT

Build the Candidate Client using Tauri 2, Rust and Vue 3 with TypeScript.

## Application Lifecycle

Implement:

1. Secure application startup.
2. Centre Server discovery.
3. Manual server address configuration.
4. QR-based workstation provisioning.
5. Workstation registration.
6. Workstation authentication.
7. Centre identity verification.
8. Candidate authentication.
9. Examination eligibility.
10. Examination instructions.
11. Examination launch.
12. Submission.
13. Session termination.

## Desktop Security

Implement:

- Full-screen examination mode.
- Restricted application navigation.
- Restricted developer tools.
- Controlled clipboard access.
- Application lifecycle monitoring.
- Unauthorized termination detection.
- Secure local storage.
- Authorized recovery.

Integrate with Windows Assigned Access and application control policies.

Do not rely on Tauri alone for operating-system-level security.

## Centre Communication

Communicate with Centre Runtime over secured LAN connections.

Support:

- Server health checking.
- Connection retries.
- Reconnection.
- Local answer queue.
- Submission acknowledgement.
- Server certificate validation.

The client must not require internet access.

Create Windows installers and provide version management, automated tests and deployment documentation.

## Phase Acceptance Criteria

- Candidate Client installs on supported Windows workstations.
- Workstation registration works.
- Centre discovery and manual configuration work.
- Candidate authentication and eligibility checks work.
- Kiosk configuration is documented and tested.
- Client operates without internet access.
