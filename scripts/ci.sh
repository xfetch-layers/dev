#!/usr/bin/env bash
# Local CI for the dev layer category.
set -euo pipefail
cd "$(dirname "$0")/.."

cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
python3 scripts/generate_catalog.py --check
python3 -m json.tool index.json >/dev/null
