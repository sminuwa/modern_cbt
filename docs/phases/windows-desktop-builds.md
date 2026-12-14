# Windows desktop builds (Centre Manager + Candidate Client)

> Status: **CI workflow ready** — produce installers on `windows-latest` (cannot cross-compile Tauri GUI apps from macOS).

## Artifacts

| App | NSIS (recommended) | MSI |
|---|---|---|
| Centre Manager | `CBT Centre Manager_*_x64-setup.exe` | `CBT Centre Manager_*_x64_en-US.msi` |
| Candidate Client | `CBT Candidate Client_*_x64-setup.exe` | `CBT Candidate Client_*_x64_en-US.msi` |

Also `.sig` files when `TAURI_SIGNING_PRIVATE_KEY_PATH` is set (updater).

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

## Build on a Windows PC

```powershell
# Centre Manager
cd centre\apps\centre-manager
npm ci
$env:TAURI_SIGNING_PRIVATE_KEY_PATH = "<repo>\signing\cbt-desktop.key"
npm run tauri:build:windows
# → src-tauri\target\release\bundle\nsis\*.exe
# → src-tauri\target\release\bundle\msi\*.msi

# Candidate Client
cd client
npm ci
$env:TAURI_SIGNING_PRIVATE_KEY_PATH = "<repo>\signing\cbt-desktop.key"
npm run tauri:build:windows
```

Requires: Node 22+, Rust stable, WebView2 (usually present on Windows 10/11).

## Why not from this Mac?

Tauri Windows bundles need the MSVC/WebView2 toolchain and NSIS/WiX. Cross-compiling from macOS is unsupported for production installers.
