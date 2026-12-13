# Phase 21 – Deployment, Installation & Institutional Rollout

**Stage F – PRODUCTION READINESS**

> Status: `done` (lite — see [phase-21-notes.md](./phase-21-notes.md))

---

**Objective:** Prepare all applications for actual deployment to colleges and examination centres.

### Master Deployment

- Linux deployment.
- Nginx.
- SSL.
- PostgreSQL.
- Redis where required.
- Queue workers.
- Backups.
- Monitoring.
- Logging.
- Automated deployment.

### Centre Server Deployment

The installer should:

1. Install Centre Manager.
2. Install Centre Runtime.
3. Install PostgreSQL.
4. Create the local database.
5. Run migrations.
6. Register Windows services.
7. Configure automatic startup.
8. Configure firewall.
9. Guide network configuration.
10. Activate the centre.
11. Create the administrator.
12. Run diagnostics.

### Candidate Client Deployment

- Windows installer.
- Workstation registration.
- Centre discovery.
- Kiosk setup.
- Hardware compatibility test.
- Application updates.
- Diagnostics.

### Coding Agent Prompt

# PHASE 21 – DEPLOYMENT, INSTALLATION AND INSTITUTIONAL ROLLOUT

Prepare the complete CBT ecosystem for production.

## MASTER

Create deployment automation for:

- Laravel.
- Vue 3.
- PostgreSQL.
- Redis where required.
- Nginx.
- SSL.
- Queue workers.
- Scheduled jobs.
- Database migrations.
- Backups.
- Monitoring.
- Logging.

## CENTRE INSTALLER

Create a professional Windows installation package.

Install:

- Centre Manager.
- Centre Runtime.
- PostgreSQL.
- Required dependencies.

Configure:

- Database.
- Windows services.
- Automatic startup.
- Firewall.
- Local API.
- Network settings.
- Centre activation.
- Initial administrator.

Provide an installation wizard and network diagnostics.

## CANDIDATE CLIENT INSTALLER

Implement:

- Windows installer.
- Workstation registration.
- Centre Server configuration.
- QR provisioning.
- Kiosk configuration.
- Hardware compatibility checking.
- Version management.
- Diagnostics.
- Recovery.

## SOFTWARE UPDATES

Implement signed updates.

Maintain compatibility between:

- Master API.
- Centre Runtime.
- Examination package schemas.
- Candidate Client.

Never introduce breaking updates during active examinations.

## DOCUMENTATION

Provide:

- College onboarding guide.
- Centre installation guide.
- Centre network configuration guide.
- Workstation installation guide.
- Lecturer manual.
- Examination officer manual.
- Candidate guide.
- Backup and recovery manual.
- Technical support documentation.

Deliver production-ready applications, installers, deployment scripts and operational documentation.

## Phase Acceptance Criteria

- Master can be deployed using documented automation.
- Centre Manager and Runtime install successfully.
- Runtime starts automatically after Windows restart.
- Centre network configuration is completed successfully.
- Candidate Client can be installed and provisioned.
- Software update compatibility is tested.
- Institutional onboarding and operational documentation is complete.
