# Public institution landing + registration V1

> Status: **done**

## Shipped

- Public marketing landing at `/` (Master frontend)
- Institution application at `/register`
- Staff login remains at `/login`
- Public API: `POST /api/v1/public/institution-applications`
  - Creates a college with `status: pending`
  - Stores contact under college email/phone + `settings.institution_application`
  - Does **not** provision exam venue / runtime secrets
- Colleges list: **Activate application** for pending rows → sets `active` and runs existing venue provisioning

## Product rules

- Public apply ≠ admin `POST /colleges` (admin create still auto-provisions).
- Staff accounts are still created by admins after activation (no public user signup).

## Notes

- PRODUCT.md assumptions live in `master/frontend/PRODUCT.md` (interview tool unavailable; facts labeled inferred).
