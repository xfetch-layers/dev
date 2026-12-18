#!/usr/bin/env bash
# Local CI for the dev layer category.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
python3 scripts/generate_catalog.py --check
python3 -m json.tool index.json >/dev/null

if command -v cargo-audit >/dev/null 2>&1; then
  cargo audit
else
  echo "warning: cargo-audit is not installed; skipping RustSec audit." >&2
  echo "install it with: cargo install --locked cargo-audit" >&2
fi
