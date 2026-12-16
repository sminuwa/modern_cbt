# Windows desktop builds (Centre Manager + Candidate Client)

> Status: **CI workflow ready** — produce installers on `windows-latest` (cannot cross-compile Tauri GUI apps from macOS).

## Artifacts

| App | NSIS (recommended) | MSI | Notes |
|---|---|---|---|
| Centre Manager | `CBT Centre Manager_*_x64-setup.exe` | `CBT Centre Manager_*_x64_en-US.msi` | Includes Runtime sidecar. SQLite and sealed exam packages are created on the PC. NSIS registers `CBTCentreRuntime` |
| Candidate Client | `CBT Candidate Client_*_x64-setup.exe` | `CBT Candidate Client_*_x64_en-US.msi` | Hall PCs only — separate from Manager |

Successful CI run example: [Actions run 49381514059](https://github.com/sminuwa/modern_cbt/actions/runs/49381514059).  
Local copy after download: `dist-windows/` (gitignored preferred).

Also `.sig` files when repo secret `TAURI_SIGNING_PRIVATE_KEY` is set (updater). CI builds without that secret are unsigned installers (fine for venue install).

## All-in-one Centre Manager (V1)

Venue ICT installs **one** NSIS package:

1. Manager UI  
2. `centre-runtime.exe` (Windows service `CBTCentreRuntime`)

Opening Manager ensures the service is healthy. Runtime opens `%PROGRAMDATA%\CBT\centre\centre.db` (SQLite) and stores exam papers as sealed files. Candidate Client stays a separate installer.

Packaging pieces:

- Sidecar: `centre/apps/centre-manager/src-tauri/binaries/centre-runtime-x86_64-pc-windows-msvc.exe`
- NSIS hooks: `src-tauri/windows/hooks.nsh` → `install-centre-stack.ps1`
- Overlay config: `src-tauri/tauri.windows.conf.json`

## Build via GitHub Actions

Workflow: [`.github/workflows/windows-desktop.yml`](../../.github/workflows/windows-desktop.yml)

```bash
# From a machine with gh authenticated:
gh workflow run windows-desktop.yml
gh run watch
gh run download --name cbt-centre-manager-windows
gh run download --name cbt-candidate-client-windows
```

Or: **Actions → Windows desktop builds → Run workflow**.

CI for Manager builds `centre-runtime` and stages it as a sidecar before `tauri build`.

## Build on a Windows PC

```powershell
# Centre Manager (all-in-one)
cd centre\apps\centre-manager
npm ci
# Build + stage Runtime sidecar
cargo build -p centre-runtime --release
Copy-Item ..\..\..\target\release\centre-runtime.exe `
  src-tauri\binaries\centre-runtime-x86_64-pc-windows-msvc.exe
$env:TAURI_SIGNING_PRIVATE_KEY_PATH = "<repo>\signing\cbt-desktop.key"  # optional
npm run tauri:build:windows
# → target\release\bundle\nsis\*.exe  (workspace root target/)

# Candidate Client
cd client
npm ci
$env:TAURI_SIGNING_PRIVATE_KEY_PATH = "<repo>\signing\cbt-desktop.key"
npm run tauri:build:windows
```

Requires: Node 22+, Rust stable, WebView2 (usually present on Windows 10/11). All-in-one Manager NSIS needs admin once (per-machine + service).

## Why not from this Mac?

Tauri Windows bundles need the MSVC/WebView2 toolchain and NSIS/WiX. Cross-compiling from macOS is unsupported for production installers.
