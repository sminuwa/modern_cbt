# 9. Network Configuration Design

## Centre network roles

| Node | Typical addressability |
|---|---|
| Centre Runtime host | Static LAN IP or DHCP reservation recommended |
| Centre Manager | Same host or admin workstation on LAN |
| Candidate workstations | DHCP OK; must reach Runtime HTTPS/WSS ports |
| Master (cloud) | Public HTTPS endpoint |

## Required ports (defaults; configurable)

| Service | Port | Binding | Consumers |
|---|---|---|---|
| Runtime HTTPS API | 8443 | LAN interface | Candidate Clients, Manager |
| Runtime WSS | 8443 (same) or 8444 | LAN | Candidate Clients |
| Runtime local admin | 9443 | loopback preferred | Manager |
| PostgreSQL | 5432 | localhost only | Runtime |
| Discovery UDP/mDNS | 5353 / custom | LAN | Provisioning |
| Outbound HTTPS | 443 | NAT/firewall | Runtime → Master |

## Configuration ownership

- **Manager** provides guided network setup UX.
- **Runtime** applies and persists listen addresses, discovery settings, TLS material.
- Changes that affect live sittings require explicit admin confirmation and are blocked while critical exam state is active (configurable emergency override with audit).

## DNS / discovery

Preferred order:

1. Pinned Runtime URL on Client (production).
2. mDNS service record `_cbt-runtime._tcp`.
3. UDP beacon fallback.
4. Manual IP entry / QR.

## Firewall guidance

- Allow workstation → Runtime 8443/tcp.
- Deny workstation → Postgres.
- Deny workstation → Manager admin ports.
- Allow Runtime → Master 443/tcp outbound.
- Block inbound internet to Runtime by default.

## Multi-NIC / complex campuses

- Runtime binds to an operator-selected exam VLAN interface.
- Manager warns if discovery advertises on unintended interfaces.
- Support “exam network isolated from campus internet” topologies; sync can use a separate uplink NIC when configured.

## Time sync

- Runtime synchronizes time from trusted source when online (NTP/Master timestamp).
- Exam deadlines evaluated using Runtime clock, not Candidate Client OS clock.
- Clients receive server time offsets over WS/REST for display only.
