# Phase 21 — Centre & Candidate rollout (lite)

## Centre (per venue)
1. Install PostgreSQL locally (Runtime DB).
2. Install / run **Centre Runtime** (binds admin on loopback + candidate LAN port).
3. Install **Centre Manager**; open and link Cloud credentials (client id/secret from Master).
4. Confirm Cloud online; download packages for exam day.
5. Firewall: allow candidate LAN → Runtime student port; block admin from WAN.
6. Register workstations when Candidate Client first connects.
7. Use Manager **Reports** for attendance / sync history during the day.
8. Push outbound results when online.

### Installer packaging (deferred MSI)
Future Windows installer should: install Manager + Runtime, create DB, migrate, register services, open firewall for student port, launch first-run link wizard.

## Candidate Client
1. Install on exam PCs (current: run Tauri/dev or portable build).
2. Discover centre via LAN / configured join address from Manager Overview.
3. Hardware check: camera if attendance monitoring enabled.
4. Kiosk / fullscreen per centre settings.
5. Updates: replace binary; keep local answer queue intact if mid-exam (prefer idle PCs).

## Institutional checklist
- [ ] Master URL + TLS verified from centre network
- [ ] One dry-run exam with 5 candidates end-to-end
- [ ] Results visible on Master for correct college
- [ ] Offline push after intentional disconnect
- [ ] Rollback contact / backup restore tested once
