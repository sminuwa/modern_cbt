# Master Laravel Rust — M5 Notes

Examination centres + servers (Phase 09 parity).

## Delivered

- Migration `2026_12_06_050000`: `examination_centres`, `centre_college`, `centre_servers`, `centre_status_events`
- Models: `ExaminationCentre` (`type` → `centre_type`), authorizations, servers, status events
- Support: `centre_presenter`, `centre_service` (create / approve / activate / suspend / authorize / register / activate / revoke / heartbeat / for-college)
- Routes:
  - `GET|POST /centres`, `GET /centres/{id}`
  - `POST .../approve|activate|suspend|authorize-college`
  - `POST .../servers`, `.../servers/{id}/activate|revoke|heartbeat`
  - `GET /colleges/{college}/centres`
- Seed: MAIN, ENG, CITY, NORTH, WEST (FCT demo anchors)
- `/version` phase → `M5`
- Test: lifecycle → server credentials → heartbeat auth → college list

## Run

```bash
export PATH="$HOME/.laravel/bin:$PATH"
cd master/backend-rust
laravel migrate:fresh --seed
cargo test --test api
laravel serve --port=8001
```

## Gaps vs PHP (acceptable for M5 exit)

- Centre PATCH / update
- `DELETE .../colleges/{college}` revoke-authorization
- Index filters / pagination / scoped non-admin listing
- Bulk centre demo seed beyond anchors
- assign-centres on examinations (exam package centre binding)

## Next (M6)

Cutover & decommission PHP Master — see [M6 notes](./master-laravel-rust-m6-notes.md).
