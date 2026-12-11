# Idempotency-Key Conventions

## When required

Required on:

- Candidate answer submissions and final submit
- Centre → Master sync event posts
- Centre registration activation retries
- Any “create once” command that may be retried

## Header

```http
Idempotency-Key: 550e8400-e29b-41d4-a716-446655440000
```

- Value MUST be a UUID string
- Scope: per credential (centre credential or workstation/session token)
- Retention: ≥ 24 hours (centres: until sitting sealed + sync confirmed)

## Server behavior

1. First request with key processes normally and stores response fingerprint.
2. Retry with same key + same payload returns original result (`200`/`201` as appropriate).
3. Retry with same key + different payload returns `409 conflict` with `code=idempotency_payload_mismatch`.
4. Missing key on required endpoints returns `400` / `validation_failed`.

## Event UUIDs

Domain events also carry their own `event_id` UUID. Idempotency-Key protects the HTTP attempt; `event_id` protects business dedupe in outbox/import.
