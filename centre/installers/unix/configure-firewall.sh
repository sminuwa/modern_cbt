#!/usr/bin/env bash
# CBT Centre Runtime — Phase 11 firewall helper (requires root / polkit).
# Does NOT open PostgreSQL to the LAN.

set -euo pipefail

API_PORT="${1:-9080}"
DISCOVERY_PORT="${2:-49080}"

if command -v ufw >/dev/null 2>&1; then
  ufw allow "${API_PORT}/tcp" comment "CBT Centre Runtime API" || true
  ufw allow "${DISCOVERY_PORT}/udp" comment "CBT Centre Discovery" || true
  ufw deny 5432/tcp comment "CBT Centre Block Postgres LAN" || true
  echo "ufw rules applied for TCP/${API_PORT} and UDP/${DISCOVERY_PORT}; 5432 denied."
  exit 0
fi

if command -v firewall-cmd >/dev/null 2>&1; then
  firewall-cmd --permanent --add-port="${API_PORT}/tcp"
  firewall-cmd --permanent --add-port="${DISCOVERY_PORT}/udp"
  firewall-cmd --permanent --add-rich-rule='rule family="ipv4" port port="5432" protocol="tcp" reject'
  firewall-cmd --reload
  echo "firewalld rules applied for TCP/${API_PORT} and UDP/${DISCOVERY_PORT}; 5432 rejected."
  exit 0
fi

echo "No ufw/firewalld found. Open TCP/${API_PORT} and UDP/${DISCOVERY_PORT}; keep 5432 closed to the LAN." >&2
exit 1
