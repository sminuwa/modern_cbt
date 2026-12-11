# Examination Package Signing & Verification

## Goals

- Prevent tampered exam content at centres
- Support commercial multi-college distribution
- Keep candidate projections free of answer keys

## Signed artifacts

1. **Content blob** — opaque package bytes (may include restricted marking section encrypted/internal)
2. **Manifest** — `examination-package-manifest.json`
3. **Signature** — `package-signature.json`

## Signing (Master)

1. Build package content + compute `content_sha256`
2. Write manifest with version + assigned centres
3. Sign payload: `content_sha256 || package_id || version` using Master private key
4. Publish signature with `key_id` and algorithm (`ed25519` preferred; `rsa-pss-sha256` allowed)

## Verification (Centre Runtime)

1. Confirm package assigned to this centre
2. Load trusted public key by `key_id`
3. Verify signature
4. Recompute hash of downloaded blob; compare to manifest
5. Persist verification record
6. Materialize **candidate-safe** projection (`candidate_safe=true` views) that omits keys/marking schemes

## Failure codes

| Condition | Error code |
|---|---|
| Bad signature | `package_signature_invalid` |
| Hash mismatch | `package_hash_mismatch` |
| Unknown key | `package_key_unknown` |
| Not assigned to centre | `package_not_assigned` |

## Key management

- Master maintains signing keypair(s); Runtime trusts pinned public keys
- Rotation: publish new `key_id`, keep old keys for verification window
- Compromised key: revoke `key_id`, re-sign affected packages
