# 8. Native Desktop Architecture

## Applications

| App | Shell | UI | Native logic |
|---|---|---|---|
| Centre Manager | Tauri 2 | Vue 3 | Rust commands talking to Runtime |
| Candidate Client | Tauri 2 | Vue 3 | Rust networking, secure store, device adapters, lockdown hooks |

Centre Runtime is **not** a desktop UI app; it is a Windows service.

## Centre Manager process model

```text
Installer package
 ├── Centre Runtime (Windows service)
 └── Centre Manager (desktop app)
```

- Separate processes and failure domains.
- Manager authenticates to Runtime local admin API.
- Manager crash/close must leave Runtime running.
- Runtime start-on-boot independent of user login where policy requires.

## Candidate Client process model

```text
Candidate Client
├── UI thread (Vue)
├── Rust core (API client, persistence, crypto)
├── Device adapters (camera, fingerprint)
└── Optional watchdog / kiosk helpers
```

### Secure examination environment (requirements)

- Fullscreen exam mode with exit controls disabled except authorized abort flows.
- Block common distraction paths where OS policy allows (configurable hardening levels).
- Local encrypted draft store for answers.
- Clear separation between practice/diagnostic mode and live exam mode.
- Capture attendance before unlocking live items when policy requires biometrics.

## Hardware adapter pattern

```text
App (Rust) → DeviceAdapter trait → Vendor SDK bridge → SimulatedAdapter (dev/test)
```

- Never hardcode a single fingerprint/camera vendor into domain logic.
- Simulation adapters mandatory for CI and developer machines without hardware.

## Update strategy (architectural)

- Manager/Runtime shipped as co-versioned centre package when possible.
- Candidate Client updates separately but must negotiate API compatibility with Runtime (`api_version`).
- Reject starting a live sitting if Client/Runtime contract major version mismatches.

## Logging & crash data

- Structured logs locally.
- PII/biometric raw data excluded from default logs.
- Crash reports may sync via Runtime outbox when approved.
