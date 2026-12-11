# Phase 11 – Network Configuration, LAN Discovery & Installation Management

**Stage C – CENTRE INFRASTRUCTURE**

> Status: `done`

Implementation notes: [phase-11-notes.md](./phase-11-notes.md) · Network guide: [centre/docs/phase-11-network.md](../../centre/docs/phase-11-network.md)

---

**Objective:** Make centre deployment easy for institutional ICT officers.

### Network Configuration

- Ethernet interface discovery.
- Wi-Fi interface discovery.
- DHCP configuration.
- Static IPv4 configuration.
- Subnet mask.
- Gateway.
- DNS.
- API port.
- Server hostname.
- Firewall rules.
- IP conflict detection.
- Network diagnostics.

### Example Network

| Device | IP address |
|---|---|
| Centre Server | 192.168.10.10 |
| Candidate PC 01 | 192.168.10.101 |
| Candidate PC 02 | 192.168.10.102 |
| Candidate PC 03 | 192.168.10.103 |
| Candidate PC 100 | 192.168.10.200 |

All devices communicate over the local network.

### Discovery Options

1. Manual server IP.
2. QR code provisioning.
3. UDP discovery.
4. mDNS or local DNS.

### Coding Agent Prompt

# PHASE 11 – NETWORK CONFIGURATION, LAN DISCOVERY AND INSTALLATION MANAGEMENT

Implement network administration and installation support for the native Centre Manager.

## Network Discovery

Discover available:

- Ethernet adapters.
- Wi-Fi adapters.
- Network interfaces.
- Current IPv4 addresses.
- Subnet masks.
- Gateways.
- DNS servers.
- Interface status.

## Network Configuration

Support:

- DHCP.
- Static IPv4.
- IP address.
- Subnet mask.
- Default gateway.
- DNS.
- API listening address.
- API port.
- Server hostname.

Network changes must require explicit administrator approval.

Validate configuration before applying changes.

Provide a recovery mechanism if network changes disconnect the Centre Manager.

Do not automatically overwrite existing network settings.

## Firewall

Create an installation-time firewall configuration.

Restrict the Centre Runtime API and WebSocket service to authorized local networks.

Never expose PostgreSQL directly to candidate computers.

## Workstation Discovery

Support:

- Manual server address.
- QR code provisioning.
- UDP broadcast discovery.
- Optional mDNS discovery.

Discovery must verify centre identity and server authorization.

Do not automatically trust arbitrary servers found on the LAN.

## Security

Use HTTPS for candidate-to-centre communication, with a properly provisioned and trusted local certificate strategy.

## Installer

Create a Windows installer that:

- Installs Centre Runtime.
- Installs Centre Manager.
- Configures PostgreSQL.
- Registers Windows services.
- Applies firewall rules.
- Initializes databases.
- Performs network diagnostics.
- Provides centre activation.

Where privileged network configuration is required, use a narrowly scoped elevated helper and request explicit administrator confirmation.

Deliver working installers and documentation.

## Phase Acceptance Criteria

- Network interfaces are detected.
- DHCP and static IP configuration are supported.
- Network changes require confirmation.
- Firewall rules are restricted to required traffic.
- Candidate workstations can discover or manually connect to the Centre Runtime.
- Server identity is verified.
- Network recovery procedures are tested.
