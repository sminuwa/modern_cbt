# Future Features Backlog

Living list of product ideas and enhancements that are **not** in the current build.  
Add new items at the top of each section. When an item ships, move it to **Done** with the date and phase/PR note.

**How to update**

- Prefer short, concrete items (problem → intended behaviour).
- Tag with area: `questions` · `scoring` · `registration` · `exams` · `centres` · `client` · `analytics` · `platform`
- Optional priority: `P0` must-have · `P1` high · `P2` nice-to-have

---

## Open

### Scoring / Questions

| ID | Priority | Area | Feature | Notes |
|---|---|---|---|---|
| FF-001 | P1 | scoring | **Fuzzy / tolerant marking for fill-blank & short-answer** | Today answers match **exactly** against the accepted list (optional case-insensitivity only). Typos like “Graphical Users Interface” or “Graphic User Interface” vs accepted “Graphical User Interface” **do not** count. **Desired:** configurable tolerance (e.g. Levenshtein / similarity threshold, optional synonym list, whitespace/punctuation normalisation) so near-miss answers can score full or partial marks. Author should still be able to force exact-only per question. Likely owns with Phase 18 scoring engine (Centre Runtime). |
| FF-002 | P2 | questions | Suggest alternate accepted answers while authoring | When saving fill-blank/short-answer, optionally suggest common variants (abbreviations, spelling) for the author to tick into `accepted`. |

### Registration / Candidates

| ID | Priority | Area | Feature | Notes |
|---|---|---|---|---|
| FF-010 | P2 | registration | Registration cohorts entity | Formal `cohort` / event registry instead of free-text `label` for `mode=event`. |

### Examinations / Packages

| ID | Priority | Area | Feature | Notes |
|---|---|---|---|---|
| FF-020 | P2 | exams | Eligibility editor on exam UI | Surface registration mode / filters on the exam settings screen (JSON exists; UI incomplete). |

### Platform / Analytics

| ID | Priority | Area | Feature | Notes |
|---|---|---|---|---|
| FF-030 | P2 | analytics | Live examination activity from real data | Dashboard “Examination activity” chart currently uses placeholder series by period. |

---

## Parked / Needs decision

_Items that need product/architecture choice before design._

| ID | Area | Topic | Decision needed |
|---|---|---|---|
| — | scoring | Fuzzy mark policy | Full marks vs partial credit; default off vs on; max edit distance vs % similarity; whether tolerant marks require moderator review. |

---

## Done

| ID | Shipped | Feature | Where |
|---|---|---|---|
| — | — | — | — |

---

## Changelog

| Date | Change |
|---|---|
| 2026-12-06 | Created backlog; added FF-001 fuzzy fill-blank/short-answer marking from product discussion. |
| 2026-12-06 | Added FF-010 registration cohorts, FF-020 eligibility editor, FF-030 live activity chart. Platform nav/terminology alignment documented in [central-core-ui.md](./central-core-ui.md) / [platform-alignment-changelog.md](./platform-alignment-changelog.md). |
