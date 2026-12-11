# 10. Authentication & Authorization Architecture

## Actor classes

| Actor | Authenticates to | Credential type |
|---|---|---|
| Master user (admin/lecturer/officer) | Master | Password + session/token (SSO later optional) |
| Centre Runtime | Master | Centre client credentials (ID + secret), revocable |
| Centre Manager operator | Runtime (local) | Local admin account / bootstrap token |
| Workstation | Runtime | Workstation credential |
| Candidate candidate | Runtime | Exam credentials + optional biometric binding |

## Master authorization

- Role-based access control (RBAC) scoped by college.
- Platform super-admin outside college scope.
- Policy checks on every sensitive operation (publish, assign centre, release results).
- Tenant isolation enforced in authorization layer, not only UI hiding.

## Centre credential lifecycle

```text
Master issues centre credentials
  → delivered via secure activation (one-time code / QR / out-of-band)
  → Runtime stores hashed/encrypted secret material
  → Runtime uses creds for cloud sync
  → Master can rotate or revoke
```

Scopes examples: `packages:pull`, `results:push`, `roster:pull`, `heartbeat`.

## Workstation & session auth

1. Workstation registers with Runtime (pending/approved).
2. Receives workstation credential.
3. Candidate login creates `candidate_session` bound to workstation + sitting.
4. Session token authorizes candidate APIs only.
5. Submit/end transitions invalidate token for item access.

## Authorization matrix (Runtime)

| Action | Workstation token | Candidate session | Local admin |
|---|---|---|---|
| Fetch candidate exam view | — | yes | — |
| Submit answers | — | yes | — |
| View answer keys | no | no | no (keys via internal marking only) |
| List all candidates | no | no | yes |
| Change network config | no | no | yes |
| Force submit / incident | no | no | yes |

## Cryptography baseline

- TLS everywhere outside local loopback exceptions documented in ADRs.
- Package signatures: asymmetric (Master signs, Runtime verifies).
- Secrets at rest: OS-backed secure storage / encrypted columns.
- Passwords: strong salted hashing (Master).
- Biometric templates: see biometric spec — never log raw samples.

## Audit

- Master: who published/approved/assigned/released.
- Runtime: logins, attendance, admin actions, credential use failures.
- Auth failures rate-limited and alertable in Manager.
