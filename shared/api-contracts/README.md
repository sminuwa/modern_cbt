# Shared API Contracts

Versioned communication contracts for Master, Centre Runtime, Centre Manager, and Candidate Client.

## Layout

```text
api-contracts/
  conventions/     # REST, versioning, errors, idempotency
  openapi/         # OpenAPI 3.1 specs
schemas/v1/        # JSON Schema (Draft 2020-12)
```

## Rules

1. Applications must not invent incompatible formats.
2. All public HTTP APIs are versioned under `/v1`.
3. Distributed IDs are UUIDs (RFC 4122, string form).
4. Candidate-facing APIs never expose answer keys or marking schemes.
5. Breaking changes require a new major API version.

## Specs

| Spec | Audience |
|---|---|
| [openapi/master-v1.yaml](./openapi/master-v1.yaml) | Master cloud API (centres + admin integrations) |
| [openapi/centre-runtime-v1.yaml](./openapi/centre-runtime-v1.yaml) | Centre Runtime LAN API |

Human overview: [docs/contracts/README.md](../../docs/contracts/README.md)
