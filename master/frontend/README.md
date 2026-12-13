# Master / Central System UI

Canonical **Master Platform** admin UI for Modern CBT ([ADR-011](../../docs/architecture/adr/ADR-011-central-core-vue3-master-ui.md)).

Previously developed as `cbt-central-core-vue3`; this directory is now the maintained path.

## Stack
- Vue 3 + Vite
- Tailwind CSS 3
- lucide-vue-next icons

## Run locally
```bash
cp .env.example .env   # optional; Vite proxies /api → :8001
npm install
npm run dev
```

## Production build
```bash
npm run build
npm run preview
```

See [`docs/central-core-ui.md`](../../docs/central-core-ui.md) for nav and product language.
