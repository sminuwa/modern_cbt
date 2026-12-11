# 2. Application Responsibility Matrix

Legend: **O** = owns/system of record, **C** = contributes/operates, **R** = reads, **—** = not involved

## Functional responsibilities

| Capability | Master | Manager | Runtime | Candidate Client |
|---|---|---|---|---|
| Multi-college tenancy | O | — | — | — |
| User & role administration | O | — | — | — |
| Academic structure (faculties, courses) | O | — | R (subset) | — |
| Candidate roster management | O | — | R (assigned sitting) | R (self identity) |
| Question bank authoring | O | — | — | — |
| Examination configuration | O | — | R (package) | R (candidate view) |
| Exam approval / publishing | O | — | — | — |
| Centre registration | O | C (activation) | C (holds creds) | — |
| Network / LAN configuration | — | O (UX) | C (applies bind/listen) | C (connect) |
| Runtime service lifecycle | — | C (control) | O | — |
| Pull exam packages | O (publish) | R (status) | O (store/verify) | — |
| Candidate authentication (exam day) | — | — | O | C (UI/capture) |
| Biometric attendance | — | R (status) | O | C (capture) |
| Workstation registration | — | R | O | C |
| Exam delivery UI | — | — | C (API) | O |
| Answer persistence | — | — | O (authoritative) | C (local draft) |
| Local scoring | — | R | O | — |
| Live monitoring / incidents | R (after sync) | R | O | C (heartbeats) |
| Results moderation / release | O | — | C (local calc) | — |
| Institutional reporting | O | — | — | — |
| Hardware diagnostics | — | O (UX) | C (adapters) | C (device access) |
| Cloud sync engine | C (endpoints) | R (progress) | O (queue/worker) | — |

## Security responsibilities

| Concern | Master | Manager | Runtime | Candidate Client |
|---|---|---|---|---|
| Issue centre credentials | O | — | R | — |
| Verify exam package signatures | C (sign) | — | O (verify) | — |
| Enforce tenant isolation | O | — | C (assigned colleges only) | — |
| Lock down exam environment | — | — | C (policy) | O |
| Never expose answer keys to candidates | O (policy) | — | O (API filter) | must not store keys |
| Audit cloud admin actions | O | — | — | — |
| Audit centre exam actions | R (synced) | R | O | C |

## Process / deployment responsibilities

| Concern | Master | Manager | Runtime | Candidate Client |
|---|---|---|---|---|
| Cloud hosting / HA | O | — | — | — |
| Windows service install | — | C (bundled installer) | O | — |
| Desktop app install | — | O | — | O |
| Auto-start after reboot | — | — | O | optional (kiosk) |
| Independent process lifetime | n/a | must not kill Runtime | independent | independent |

## Explicit non-responsibilities

- Master does **not** run live LAN exam sessions.
- Manager does **not** store authoritative answers or score keys as source of truth.
- Runtime does **not** author institutional question banks.
- Candidate Client does **not** call Master directly during examinations.
