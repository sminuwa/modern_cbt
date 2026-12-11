# Standard Error Responses

All error responses use HTTP status + this JSON body:

```json
{
  "error": {
    "code": "validation_failed",
    "message": "Human-readable summary",
    "request_id": "550e8400-e29b-41d4-a716-446655440000",
    "details": [
      { "field": "email", "code": "invalid", "message": "Must be a valid email" }
    ]
  }
}
```

## Rules

- `code` is a stable snake_case machine code
- `message` is safe to show operators; never include secrets or answer keys
- `details` is optional
- `request_id` echoes `X-Request-Id` when provided, else server-generated UUID

## Common codes

| HTTP | code | Meaning |
|---|---|---|
| 400 | `bad_request` | Malformed JSON / generic client error |
| 401 | `unauthenticated` | Missing/invalid credentials |
| 403 | `forbidden` | Authenticated but not allowed |
| 404 | `not_found` | Resource missing |
| 409 | `conflict` | State conflict |
| 422 | `validation_failed` | Semantic validation errors |
| 429 | `rate_limited` | Too many requests |
| 500 | `internal_error` | Unexpected server failure |
| 503 | `service_unavailable` | Temporary outage |

## Domain codes (examples)

- `package_signature_invalid`
- `package_hash_mismatch`
- `centre_credential_revoked`
- `workstation_not_registered`
- `sitting_not_open`
- `answer_key_forbidden` (attempt to access keys via candidate API)
