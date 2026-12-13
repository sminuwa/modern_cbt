# Desktop app updates (Centre Manager + Candidate Client)

> Status: **V1.1 — policy gate + silent in-app install** (needs signed release artifacts)

## Behaviour
- On open, each app checks Master (via Runtime proxy):
  - Policy: `GET /v1/updates/{app}?current=…`
  - Silent install feed: `GET /v1/updates/{app}/tauri?current=&target=&arch=`
- Master:
  - `GET /api/v1/desktop-updates/{app}`
  - `GET /api/v1/desktop-updates/{app}/tauri` (Tauri `latest.json` shape; **204** = no update)
- **Soft:** notify + **Later** (skip budget, default 3)
- **Hard:** block when `force`, below `min_supported`, or skips exhausted
- **Install update:** Tauri updater downloads signed artifact, installs (Windows passive), then **relaunch**
- Fallback: **Download installer** opens `download_url` when silent platforms are missing
- Offline Master: check fails soft — venue stays usable

## Signing
Keys live under `signing/` (see `signing/README.md`).

```bash
# private key for CI / release machines only
export TAURI_SIGNING_PRIVATE_KEY_PATH="$PWD/signing/cbt-desktop.key"
cd centre/apps/centre-manager && npm run tauri -- build
# produces updater artifacts + .sig when createUpdaterArtifacts is true
```

Public key is embedded in both apps’ `tauri.conf.json` → `plugins.updater.pubkey`.

## Configure a silent release (Master env)
```bash
export DESKTOP_UPDATES_JSON='{
  "centre-manager": {
    "latest_version": "0.2.0",
    "min_supported": "0.1.0",
    "force": false,
    "max_skips": 3,
    "title": "Centre Manager 0.2",
    "notes": "Silent update available.",
    "download_url": "https://releases.example.edu/cbt-centre-manager-0.2.0.msi",
    "pub_date": "2026-12-13T00:00:00Z",
    "platforms": {
      "windows-x86_64": {
        "url": "https://releases.example.edu/cbt-centre-manager-0.2.0-setup.exe",
        "signature": "<contents of .sig file>"
      },
      "darwin-aarch64": {
        "url": "https://releases.example.edu/CBT.Centre.Manager.app.tar.gz",
        "signature": "<contents of .sig file>"
      }
    }
  },
  "candidate-client": {
    "latest_version": "0.2.0",
    "min_supported": "0.1.0",
    "force": true,
    "max_skips": 0,
    "title": "Candidate Client 0.2",
    "notes": "Required security update.",
    "platforms": {
      "windows-x86_64": {
        "url": "https://releases.example.edu/cbt-candidate-0.2.0-setup.exe",
        "signature": "<sig>"
      }
    }
  }
}'
```

`silent_install_ready` is true when `platforms` is non-empty. Without platforms, UI still notifies and can open `download_url`.

## Dev defaults
Unset env → both apps stay on `0.1.0` with empty platforms (no prompt).

Local HTTP updater endpoints use `dangerousInsecureTransportProtocol` for Runtime `127.0.0.1` / LAN. Production Master should be **HTTPS**; point `plugins.updater.endpoints` (or dynamic `silent_endpoint`) at TLS URLs and consider turning insecure transport off for production builds.

## Ops tip
- Security break → `force: true` or raise `min_supported`
- Minor polish → soft + `max_skips: 3` + signed `platforms` for one-click install
