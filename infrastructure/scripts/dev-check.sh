#!/usr/bin/env bash
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT"

echo "==> cargo check"
cargo check --workspace

echo "==> cargo test (lib/unit)"
cargo test --workspace

echo "==> Master Laravel Rust API tests"
(
  cd master/backend-rust
  cargo test --test api
)

echo "==> Master frontend build"
(
  cd master/frontend
  npm run build
)

echo "Baseline checks passed."
