# Master Laravel Rust — M4 Notes

Examinations + workflow + signed packages (Phase 07–08 parity).

## Delivered

- Migration `2026_12_06_040000`: examinations (+ workflow columns), sections, items, pools, packages, workflow events; `colleges.settings` JSON
- Models for exam graph + packages + workflow events
- `PackageSigner` (Ed25519, APP_KEY-derived seed, PHP message format)
- Create exam (default Section A), add items/pools, preview (candidate-safe), submit (locks questions)
- Workflow: start-review, return, approve, publish → package `1.0.0` with manifest + signature
- Queue + packages list
- `/version` phase → `M4`
- Test: preview hides keys → submit locks edit → approval required → publish signs

## Run

```bash
export PATH="$HOME/.laravel/bin:$PATH"
cd master/backend-rust
laravel migrate:fresh --seed
cargo test --test api
laravel serve --port=8001
```

## Gaps vs PHP (acceptable for M4 exit)

- Section PATCH, remove item/pool, revert-draft
- Workflow settings PATCH / departmental mode depth
- assign-centres + centre tables (M5)
- Bulk examination demo seed
- Package distribute / show by id
- Golden vector cross-check vs PHP sodium (same algorithm; APP_KEY env must match)

## Next (M5)

Centres + servers + heartbeats / authorize-college.
