# REST Conventions

## Base URLs

| System | Base |
|---|---|
| Master | `https://{master-host}/api/v1` |
| Centre Runtime (LAN) | `https://{runtime-host}:8443/v1` |
| Centre Runtime admin (loopback) | `https://127.0.0.1:9443/v1/admin` |

## Methods

| Method | Use |
|---|---|
| GET | Read |
| POST | Create / command / non-idempotent action (still may use Idempotency-Key) |
| PUT | Full replace of a known resource |
| PATCH | Partial update |
| DELETE | Remove / revoke |

## Resource naming

- Plural nouns: `/colleges`, `/examinations`, `/centres`
- Nested only when ownership is clear: `/examinations/{examId}/publications`
- Prefer flat IDs over deep nesting beyond two levels

## Headers

| Header | Required | Notes |
|---|---|---|
| `Authorization` | when authenticated | `Bearer {token}` |
| `Content-Type` | for bodies | `application/json` |
| `Accept` | recommended | `application/json` |
| `Idempotency-Key` | mutating sync/submit | UUID string |
| `X-Request-Id` | recommended | UUID for tracing |
| `X-Centre-Id` | centre→master | centre UUID |

## Success envelopes

Prefer direct resource JSON for single resources and collections:

```json
{ "data": [ ... ], "meta": { "page": 1, "per_page": 25, "total": 100 } }
```

Single resource may be returned as the object itself or `{ "data": { ... } }`. Master and Runtime must stay consistent per OpenAPI operation.

## Timestamps

- ISO-8601 UTC with `Z` suffix, e.g. `2026-12-05T13:00:00Z`
- Do not trust Candidate Client clocks for deadlines

## Pagination

Cursor or page/per_page as documented per endpoint. Default `per_page=25`, max `100`.
