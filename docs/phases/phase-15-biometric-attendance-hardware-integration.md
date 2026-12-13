# Phase 15 – Biometric Attendance & Hardware Integration

**Stage D – CANDIDATE DESKTOP CLIENT**

> Status: `done` (lite: device webcam attendance + in-exam preview; fingerprint / SDK hardware → future)

---

**Objective:** Integrate the physical hardware required to identify candidates and record attendance.

### Camera Functionality

- Camera discovery.
- Camera preview.
- Photograph capture.
- Photograph quality validation.
- Face verification adapter.
- Optional periodic examination snapshots.
- Incident evidence.

### Fingerprint Functionality

- Scanner discovery.
- Fingerprint capture.
- Template handling.
- 1:1 identity matching.
- Verification outcomes.
- Hardware failure handling.

### Additional Hardware

- QR scanner.
- Barcode scanner.
- Smart card reader.

### Attendance Workflow

```text
Candidate enters candidate number
          |
          v
Centre validates eligibility
          |
          v
Camera captures photograph
          |
          v
Fingerprint verification
          |
          v
Centre records attendance
          |
          v
Workstation assigned
          |
          v
Examination authorized
```

Manual verification by an examination officer must be supported.

### Coding Agent Prompt

# PHASE 15 – BIOMETRIC ATTENDANCE AND HARDWARE INTEGRATION

Extend the Candidate Client with a modular Rust hardware abstraction layer.

## Hardware Interfaces

Create adapters for:

- USB webcams.
- Fingerprint scanners.
- Smart card readers.
- QR scanners.
- Barcode scanners.

## Camera

Implement:

- Device discovery.
- Device selection.
- Live preview.
- Photograph capture.
- Capture quality validation.
- Secure photograph transfer.
- Configurable examination snapshots.
- Face verification adapter interface.

## Fingerprint

Implement:

- Scanner discovery.
- Manufacturer SDK adapters.
- Fingerprint capture.
- Secure template processing.
- 1:1 candidate verification.
- Verification outcome.
- Device error recovery.

Do not assume all fingerprint scanners use the same SDK.

Start with one documented, supported fingerprint scanner model.

## Attendance

Implement:

1. Candidate identification.
2. Eligibility validation.
3. Photograph capture where required.
4. Fingerprint verification where required.
5. Attendance registration.
6. Verification audit record.
7. Workstation allocation.
8. Examination authorization.

Provide manual verification as a fallback.

## Privacy

- Encrypt biometric templates.
- Avoid unnecessary retention of raw fingerprint images.
- Separate biometric records by institution.
- Restrict biometric access.
- Support retention and deletion policies.
- Do not expose biometric templates to the candidate-facing interface.

Implement hardware simulation so tests can run without physical devices.

Deliver integration documentation and hardware compatibility tests.

## Phase Acceptance Criteria

- Camera devices can be discovered and tested.
- Photograph capture works.
- One supported fingerprint scanner can perform 1:1 verification.
- Manual verification fallback works.
- Biometric data is protected.
- Hardware failures do not permanently block authorized attendance workflows.
