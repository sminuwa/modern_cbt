# CBT Central Core — Vue 3 Dashboard

Canonical **Master / Central System UI** for the Modern CBT platform ([ADR-011](../docs/architecture/adr/ADR-011-central-core-vue3-master-ui.md)).

A responsive administration dashboard for multi-institution Computer-Based Testing.

## Stack
- Vue 3 + Vite
- Tailwind CSS 3
- lucide-vue-next icons
- Responsive desktop, tablet and mobile layouts

## Run locally
```bash
npm install
npm run dev
```

## Production build
```bash
npm run build
npm run preview
```

## Included UI
- Central platform sidebar and navigation
- Session selector and global search
- Institutional/examination KPI cards
- Examination activity chart
- Platform health and synchronization panels
- Recent examinations and centre status tables
- Quick actions and notifications
- Responsive mobile navigation

## Notes
This is a frontend starter with representative demo data. Connect the views to your Laravel API, authentication, authorization and real reporting endpoints before production use. Replace the sample session dates and figures with live platform data.

## Visual direction
Institutional ops UI: deep navy sidebar, teal accent, IBM Plex Sans, readable type scale, calmer KPI cards (no purple default theme).

## UI standards
Create / edit / delete / filter actions use **modals** (not side panels). See [docs/ui-standards.md](../docs/ui-standards.md).
