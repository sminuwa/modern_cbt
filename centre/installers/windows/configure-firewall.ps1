# CBT Centre Runtime — Phase 11 firewall helper (run elevated)
# Does NOT open PostgreSQL to the LAN.

param(
  [int]$ApiPort = 9080,
  [int]$DiscoveryPort = 49080,
  [int]$PgPort = 5433
)

$ErrorActionPreference = "Stop"

function Remove-Rule([string]$Name) {
  netsh advfirewall firewall delete rule name="$Name" | Out-Null
}

Remove-Rule "CBT Centre Runtime API"
Remove-Rule "CBT Centre Runtime Discovery"
Remove-Rule "CBT Centre Block Postgres LAN"
Remove-Rule "CBT Centre Block Postgres Portable"

netsh advfirewall firewall add rule name="CBT Centre Runtime API" dir=in action=allow protocol=TCP localport=$ApiPort profile=private,domain
netsh advfirewall firewall add rule name="CBT Centre Runtime Discovery" dir=in action=allow protocol=UDP localport=$DiscoveryPort profile=private,domain
netsh advfirewall firewall add rule name="CBT Centre Block Postgres LAN" dir=in action=block protocol=TCP localport=5432 profile=any
netsh advfirewall firewall add rule name="CBT Centre Block Postgres Portable" dir=in action=block protocol=TCP localport=$PgPort profile=any

Write-Host "Firewall rules applied for API TCP/$ApiPort and discovery UDP/$DiscoveryPort."
Write-Host "PostgreSQL TCP/5432 and portable TCP/$PgPort remain blocked from inbound LAN traffic."
