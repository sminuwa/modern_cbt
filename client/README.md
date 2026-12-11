# CBT Candidate Client (Phase 14)

Tauri 2 + Vue 3 desktop app for examination workstations. Talks **only** to Centre Runtime on the LAN (no internet required).

## Flow

1. App discovers Centre Runtime on the LAN (technicians can override URL under **Centre setup**)  
2. Candidate signs in with **candidate number + password** (password = first name)  
3. Eligible open exams → instructions → fullscreen exam shell  
4. Autosave answers (+ local queue) → submit → session end  

Candidates never enter a centre join secret. Windows Assigned Access / kiosk policy should wrap this app in production; Tauri fullscreen is an application-level control only.

## Dev

```bash
# Terminal A — Centre Runtime on LAN (HOST=0.0.0.0 for real PCs)
cd centre/apps/centre-runtime
# DATABASE_URL=… ADMIN_TOKEN=… WORKSTATION_JOIN_SECRET=…

# Terminal B — Candidate Client
cd client
npm install
npm run tauri dev
```

Vite UI port: **1421** (see `src-tauri/tauri.conf.json`).

## Runtime APIs used

- `GET /v1/discovery`, `GET /v1/health`
- `POST /v1/workstations/register|heartbeat`
- `POST /v1/candidate/login`
- `GET /v1/candidate/exams`
- `POST /v1/candidate/exams/{id}/start|answers|submit`
