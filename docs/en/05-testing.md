# Dev testing

The `dev` layer is validated locally and in CI on Linux. Tests are co-located
with the feature modules under `#[cfg(test)]`, plus the layer integration tests
in the repository.

## Local checks

Run the full local CI:

```bash
bash scripts/ci.sh
```

It executes:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
python3 scripts/generate_catalog.py --check
python3 -m json.tool index.json
```

Individual commands:

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test
cargo test -- --nocapture
python3 scripts/generate_catalog.py
python3 scripts/generate_catalog.py --check
```

## What is covered

- Unit tests next to each feature module for detection, parsing, output and
  error paths.
- JSON/text output for commands that support both.
- `review` format validators for JSON, JSONC, TOML and Markdown.
- `release` version parsing and consistency checks.
- `check` command detection and execution reporting.
- Catalog generation parity (`index.json` matches `xfetch-layer.json`) and JSON
  syntax.
- Layer protocol integration through the shared `Feature`/`LayerResponse`
  behavior; the layer does not have a separate `tests/` crate.

## CI

`.github/workflows/ci.yml` runs on Ubuntu with a sibling checkout of
`xfetch-cli/api` at `dev`, patches `xfetch-layer-api` to that checkout, installs
Rust stable with `rustfmt` and `clippy`, and runs `scripts/ci.sh`.

The repository generates `index.json` from `xfetch-layer.json`; the CI check
fails if the committed index is out of date.

## Adding tests

- Put unit tests in the module they exercise with `#[cfg(test)] mod tests`.
- Cover both success and validation-error paths; validation failures should
  assert exit code `2`.
- For text output, assert stable fragments rather than brittle full-screen
  layouts.
- For JSON output, parse the object and assert keys/values.
- Add a fixture only when it is small and owned by the test.

## Troubleshooting test runs

- `cargo test` failures in `review shell` usually mean the selected interpreter
  is not installed; install `bash`, `sh` or `zsh`.
- Catalog check failures mean `index.json` is stale; run
  `python3 scripts/generate_catalog.py`.
- Clippy warnings are treated as errors; fix them before committing.
