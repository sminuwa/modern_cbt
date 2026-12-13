# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

- **Primary (public):** Institutional ICT / exam directors evaluating CBT Central Core and applying to onboard their college or exam board.
- **Secondary (staff):** Platform administrators who review pending applications and activate colleges; college staff who sign in after approval.

## Jobs

- Understand what CBT Central Core does for multi-centre examinations.
- Submit an institution application without needing an existing account.
- Sign in to the admin portal after the institution is activated.

## Capabilities

- Public marketing landing at `/`.
- Public institution application at `/register` (creates a **pending** college; does not provision exam-venue secrets).
- Staff login at `/login`.
- Platform admin activates pending colleges in Colleges, then provisions the exam venue / runtime credentials with the existing admin flow.

## Constraints

- Existing `POST /api/v1/colleges` remains platform-admin only and continues to auto-provision venues.
- Public applications must not mint runtime `client_secret` values.
- Do not invent testimonials, pricing, or SLAs.

## Terminology

- **Institution / college** — tenant organisation (same `colleges` model).
- **Application** — public submit that creates `status: pending`.
- **Activate** — platform admin sets college active and may provision the home exam venue.

## Open decisions (inferred — no interview tool available)

- Inferred: contact person is stored on the college + `settings.institution_application`; no staff user account is created until an admin invites them.
- Inferred: brand voice stays CBT Central Core (azure / navy / Montserrat) rather than a separate marketing brand.
