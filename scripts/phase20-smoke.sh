#!/usr/bin/env bash
# Phase 20-lite smoke: Master health + reports auth gate.
set -euo pipefail

BASE="${MASTER_BASE:-http://127.0.0.1:8001/api/v1}"
COLLEGE_ID="${CBT_COLLEGE_ID:-}"

echo "== health =="
curl -fsS "$BASE/health" | head -c 400
echo

echo "== unauthenticated reports (expect 401) =="
code=$(curl -s -o /dev/null -w "%{http_code}" "$BASE/colleges/00000000-0000-0000-0000-000000000001/reports/summary" || true)
if [[ "$code" != "401" && "$code" != "403" ]]; then
  echo "FAIL: expected 401/403, got $code"
  exit 1
fi
echo "ok ($code)"

if [[ -n "${CBT_TOKEN:-}" && -n "$COLLEGE_ID" ]]; then
  echo "== authenticated summary =="
  curl -fsS \
    -H "Authorization: Bearer $CBT_TOKEN" \
    -H "X-College-Id: $COLLEGE_ID" \
    -H "Accept: application/json" \
    "$BASE/colleges/$COLLEGE_ID/reports/summary?group_by=exam" | head -c 800
  echo
  echo "== export headers =="
  curl -fsSI \
    -H "Authorization: Bearer $CBT_TOKEN" \
    -H "X-College-Id: $COLLEGE_ID" \
    -H "Accept: text/csv" \
    "$BASE/colleges/$COLLEGE_ID/results/export" | tr -d '\r' | head -n 15
else
  echo "(skip authenticated checks — set CBT_TOKEN and CBT_COLLEGE_ID)"
fi

echo "phase20-smoke: passed"
