# Windows centre install helpers (all-in-one V1)

The **Centre Manager** NSIS installer is the supported venue path: it ships Manager + `centre-runtime.exe` + portable PostgreSQL, then elevates once to register the `CBTCentreRuntime` service and firewall rules.

ICT flow: **install → open Manager → link Cloud → Download exams**. Candidate Client remains a separate installer on hall PCs.

## What the installer does

1. Copies Manager, Runtime sidecar, and `resources/pgsql`.
2. Runs `install-centre-stack.ps1` (elevated):
   - Creates `%PROGRAMDATA%\CBT\centre\` (data, pgdata, logs, `runtime.env`)
   - Initializes portable Postgres on `127.0.0.1:5433` (DB `cbt_centre`)
   - Installs / starts Windows service `CBTCentreRuntime`
   - Applies firewall helper (API `9080`, discovery `49080`; blocks Postgres LAN)
3. Day-to-day Manager stays non-admin and auto-starts the service on launch.

## Manual helpers (support / repair)

```powershell
# Elevated — firewall only
.\configure-firewall.ps1 -ApiPort 9080 -DiscoveryPort 49080 -PgPort 5433

# Elevated — full stack repair (after copying files)
.\install-centre-stack.ps1 -InstallDir "C:\Program Files\CBT Centre Manager"
```

## Runtime service (manual)

```bat
centre-runtime install
sc failure CBTCentreRuntime reset= 86400 actions= restart/5000/restart/15000/restart/30000
centre-runtime start
```

## Network intent

1. Open **Centre Manager → Network**.
2. Rescan interfaces, draft DHCP or static intent.
3. **Validate**, then **Confirm & save plan** (explicit approval required).
4. If the host IP must change, run the emitted elevated `netsh` script from the saved plan while a console session remains open.
5. If Manager disconnects, reconnect using the new IP / DHCP lease and verify the discovery fingerprint.

## Discovery for candidate PCs

- Manual: `http://<centre-lan-ip>:9080/v1/discovery`
- QR / deep link: shown in Manager Network page (`cbt-centre://join?...`)
- UDP probe to port `49080` with payload `CBT_DISCOVER?`

Always compare `identity_fingerprint` before trusting a LAN response.

Unix/macOS firewall helper (ufw/firewalld): `../unix/configure-firewall.sh [api_port] [discovery_port]`.
