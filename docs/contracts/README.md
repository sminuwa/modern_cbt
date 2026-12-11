# Phase 03 – Shared API Contracts & Security Foundation

Status: **complete** (contract pack + baseline tests)

## Deliverables

| Item | Location |
|---|---|
| REST conventions | [shared/api-contracts/conventions/rest.md](../../shared/api-contracts/conventions/rest.md) |
| Versioning | [shared/api-contracts/conventions/versioning.md](../../shared/api-contracts/conventions/versioning.md) |
| Errors | [shared/api-contracts/conventions/errors.md](../../shared/api-contracts/conventions/errors.md) |
| Idempotency | [shared/api-contracts/conventions/idempotency.md](../../shared/api-contracts/conventions/idempotency.md) |
| AuthZ matrix | [authentication-authorization.md](./authentication-authorization.md) |
| Package signing | [package-signing.md](./package-signing.md) |
| OpenAPI Master | [shared/api-contracts/openapi/master-v1.yaml](../../shared/api-contracts/openapi/master-v1.yaml) |
| OpenAPI Runtime | [shared/api-contracts/openapi/centre-runtime-v1.yaml](../../shared/api-contracts/openapi/centre-runtime-v1.yaml) |
| JSON Schemas v1 | [shared/schemas/v1](../../shared/schemas/v1) |

## Hard rules

1. TLS for all non-loopback network communication.
2. Signed, scoped, revocable centre credentials.
3. Separate auth for Master users, centre admins, Runtime, and workstations.
4. Candidate APIs never expose answer keys.
5. Apps must not invent incompatible formats — extend shared contracts instead.
