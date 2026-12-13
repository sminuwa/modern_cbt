# Desktop updater signing

Used by Tauri silent in-app updates for **Centre Manager** and **Candidate Client**.

| File | Purpose |
|------|---------|
| `cbt-desktop.key` | **Private** — sign release artifacts (`TAURI_SIGNING_PRIVATE_KEY`). Never commit. |
| `cbt-desktop.key.pub` | **Public** — embedded in each app’s `tauri.conf.json` `plugins.updater.pubkey`. |

## Sign a release artifact

```bash
export TAURI_SIGNING_PRIVATE_KEY_PATH="$PWD/signing/cbt-desktop.key"
# or: export TAURI_SIGNING_PRIVATE_KEY="$(cat signing/cbt-desktop.key)"
cd centre/apps/centre-manager && npm run tauri -- build
# updater `.sig` files are produced when createUpdaterArtifacts is true
```

Point Master `DESKTOP_UPDATES_JSON` platforms at the hosted installer URL + signature string from the `.sig` file.
