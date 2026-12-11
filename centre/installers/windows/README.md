# Windows centre install helpers (Phase 11)

Full MSI/NSIS packaging lands with production rollout. These scripts cover the privileged network/firewall slice ICT officers need at install time.

## Firewall

```powershell
# From an elevated PowerShell prompt:
.\configure-firewall.ps1 -ApiPort 9080 -DiscoveryPort 49080
```

## Runtime service

```bat
centre-runtime install
sc failure CBTCentreRuntime reset= 86400 actions= restart/5000/restart/15000/restart/30000
sc start CBTCentreRuntime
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
