# Central Core UI — Current Platform Map

Canonical description of **`master/frontend`** as shipped. Prefer this over older phase notes when nav labels or product language disagree.

Last aligned: **2026-12-13**

---

## Public routes (unauthenticated)

| Path | Purpose |
|---|---|
| `/` | Marketing landing — CBT Central Core |
| `/register` | Institution application (creates **pending** college) |
| `/login` | Staff / platform admin sign-in |

Public apply does **not** provision exam-venue secrets. Platform admins activate pending colleges under **Colleges**.

---

## Terminology

| Prefer | Avoid |
|---|---|
| **Candidate** | Student (in product copy, APIs, schema) |
| **Candidate Client** | Student app / exam client (legacy) |
| **Registration** (exam roster / modes) | Course registration as the only product noun |
| **Exams** | Examination List |
| **candidate_number** | matric_number (legacy import header still accepted) |
| **Exam venue / home centre** | Multi-centre picker in V1 college exams |

**Candidate** = anyone who may sit a CBT (enrolled learners, staff promotional exams, applicants, external sitters). Type values include `student` | `staff` | `applicant` | `external` (the enum value `student` means enrolled learner type, not the product noun).

---

## Sidebar navigation (live order)

Top-level groups: **Overview**, **Operations**.

```
Overview
  Dashboard

Operations
  Institutions
    Colleges              → platform admin; venue + runtime servers on college detail
  Candidates
    Candidates            → people registry (CRUD, CSV import/export)
  Examinations
    Exams                 → author, publish/unpublish, packages, roster, pulls/pushes
    Approval Queue        → hidden when college workflow mode = direct
  Question Bank
    Questions
    Banks
    Topics
  Academic
    Faculties
    Departments
    Programmes
    Courses
    Sessions
    Semesters
    Levels
  Operations
    Live Monitoring       → centre online/stale, pulls, inbound activity (poll)
    Incidents             → Coming soon (hall incidents on Centre Manager)
  Results & Reports
    Results               → provisional scores, approve / publish
    Analytics             → pass/fail aggregates by exam/course/department/centre
    Reports               → result table + CSV export
  Sync & Monitoring
    Synchronization / System Logs → Coming soon
  Users & Access
    Users
    Roles
    Permissions
    Scope
  System Settings
    General Settings      → includes exam workflow mode (direct | approval)
    Security / Integrations → Coming soon
```

### Product decisions reflected in nav

1. **Candidates** is its own menu — not nested under Academic. Academic is structure only.
2. **Exam roster** lives on **Exams → Candidates** (import by registration number). Standalone Registration nav removed; `/registration` → Exams.
3. **Exam Packages** nav removed; package view / mark distributed / unpublish live on **Exams**. `/exam-packages` → Exams.
4. **Examination Centres** / **Centre Servers** nav removed; venue + servers live on **Colleges** detail. Legacy paths redirect to Colleges.
5. **Examinations** appears above **Question Bank**.
6. **Approval Queue** only when workflow ≠ `direct`.
7. **Users & Access** sits between Sync & Monitoring and System Settings.

---

## Key routes (path → nav)

| Path | Nav label |
|---|---|
| `/dashboard` | Dashboard |
| `/candidates` | Candidates |
| `/exams` | Exams |
| `/exams/:id/settings` (etc.) | Exams (configure hub) |
| `/approval-queue` | Approval Queue |
| `/questions` | Questions |
| `/faculties` … `/levels` | Academic entities |
| `/users`, `/roles`, `/permissions`, `/scope` | Users & Access |
| `/colleges` | Colleges |

Legacy aliases: `/examination-list` → Exams; `/exam-packages` → Exams; `/registration` → Exams; `/examination-centres` / `/centre-servers` → Colleges; `/faculties-departments` → Faculties.

---

## Exams hub (current UX)

Sections (any order after draft exists): **Configuration** · **Venue** · **Questions** · **Pools** · **Candidates** · **Review**.

- Schedule: Flatpickr starts/ends (past dates allowed); centres download only on start **day** (Phase 12).
- Header actions: Preview · **Publish** (when editable) or **Unpublish** (when published) · Delete.
- List: Pulls / Pushes reflect centre-sync acks and inbound events.

---

## Registration (product model)

| Mode | Meaning | Typical fields |
|---|---|---|
| `course` | Academic sitting | course + session (+ semester) |
| `event` | Named cohort (promo, recruitment, etc.) | label |
| `open` | Exam- or list-scoped | examination and/or label |

- **Candidates** page = identity registry only.
- **Exam Candidates step** = open-mode roster by registration numbers (primary shipped UX).
- **Eligibility** API = active candidates with `status=registered` matching a sitting scope (not a separate roster page).

Legacy API aliases: `/course-registrations` → `/registrations`.

---

## UI stack notes

- Shared **DataTable** (search, exports, server pagination, expand rows).
- Form controls use class **`control`**; selects enhanced with **Select2** (`v-select2`); datetimes use **Flatpickr** (`DateTimePicker.vue`).
- Destructive/create/edit flows use **AppModal**.
- Theme: Light / Dark / System; azure/navy tokens.

See also: [UI standards](./ui-standards.md), [Future features](./future-features.md), [Platform alignment changelog](./platform-alignment-changelog.md).
