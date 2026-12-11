# API Versioning & Compatibility

## URL versioning

Public APIs use path versioning: `/api/v1`, `/v1`.

## Compatibility rules

**Non-breaking (allowed in v1 without bump):**

- Add optional response fields
- Add optional request fields with defaults
- Add new endpoints
- Add new enum values only if clients treat unknowns safely

**Breaking (require `/v2` or coordinated major bump):**

- Remove/rename fields
- Change field types
- Make optional fields required
- Change auth schemes
- Change error code semantics

## Client negotiation

- Clients send `Accept: application/json`
- Optional `X-API-Version: 1` for diagnostics
- Candidate Client and Runtime must negotiate `api_version` at session start; refuse live sittings on major mismatch

## Deprecation

- Deprecated fields remain ≥ 1 minor release cycle with `Deprecated` header on affected ops
- Removal only in next major version
