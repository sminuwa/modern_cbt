# Central Core UI Standards

Applies to `cbt-central-core-vue3` (Master / Central System UI).

Visual language is inherited from **AeroGile Core** (`Web/Laravel/aerogilecore`): azure/navy tokens, Inter + Montserrat, transparent shell, sticky topbar, sticky sidebar, panel cards, and list toolbars.

## Forms & destructive actions

Use **modals**, not side panels or inline page sections, for:

- Create
- Edit
- Delete / deactivate
- Advanced confirmations

## Modal rules

- One job per modal
- Esc and backdrop click close non-destructive modals
- Destructive confirms use danger styling
- Primary action on the right; Cancel on the left

## Page chrome

- Shell: topbar → sidebar + main stage → breadcrumb
- Each page owns one `PageHeader`: **icon mark + title + subtitle** (+ optional actions)
- Do not put a second page title in the shell
- List pages: `PanelCard` → `ListToolbar` → table
- Table **Actions** are a dropdown in the first column (row pin), matching AeroGile `RowActions`

## Tokens

- Fonts: Inter (UI), Montserrat (display titles)
- Accent: azure `#0a6bff` on navy `#0b1e4b`
- Surfaces: paper / canvas / panel with soft azure panel shadow
- Page heading mark: compact azure chip (align with brand; keep density tight — titles are secondary to content)

## Forms controls

- Text inputs, textareas, and native selects use class **`control`**
- Every meaningful input/textarea should have a **placeholder**
- Enhance selects with **Select2** via `v-select2` (jQuery + Select2); theme CSS must match `.control` height, padding, border, and chevron
- Hide the native dual-dropdown (`select2-hidden-accessible`); do not show both native and Select2 UI
- Opt out with `data-no-select2` when a bare native select is required (rare)

## Atmosphere & theme

- `AcademicBackdrop` behind the shell and login: soft grid + dot pattern with wash fade (no figurative artwork; respects reduced motion)
- Theme switcher in the topbar: **Light / Dark / System** (`useTheme`, `html.dark`)
- Dark mode re-tints CSS variables (panel, line, ink, azure softs, help card, nav active)

## Navigation language

Canonical labels and order live in [central-core-ui.md](./central-core-ui.md). In short: **Candidates** (not Students), **Exams** (not Examination List), **Registration** under Candidates (not under Academic), Academic = structure entities only.
