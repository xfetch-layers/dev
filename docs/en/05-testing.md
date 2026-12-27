# Dev testing

The `dev` layer is validated locally and in CI on Linux. When a module has unit tests, they are
co-located in a sibling `tests.rs` file declared with `#[cfg(test)] mod tests;`.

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
cargo audit   # when cargo-audit is installed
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

The crate currently contains 98 unit tests across its sibling `tests.rs`
modules, with larger suites such as `tree/tests/`, `review/doc/tests/` and
`review/lines/tests/` split by concern under `tests/` directories.

- Layer-level progressive `--help` hierarchy, precedence, alias and help-text
  contracts across every feature and subcommand.
- `review doc` JSON/Markdown validation, directory collection, `--all` format
  inference and `--line` source context/diagnostics; `review links --all` and
  the combined `review all` report.
- Project helpers for formats, frameworks (catalog, manifests, matchers and
  scan), languages, scripts, multi-ecosystem workspace discovery, Compose port
  parsing and selected health/hygiene checks, including `.editorconfig` command
  wiring; release changelog version matching uses the parsed changelog model.
- `review` command orchestration: document validation, link extraction and
  cross-file anchor checks, file hygiene checks, changelog and schema commands,
  directory traversal, `--all`, `--line` diagnostics, `review imports`
  extraction/resolution checks, TOC rendering and `review lines` directory
  aggregation, summary and metric rendering. Pure format, link, heading,
  import, JSON Schema instance, changelog, file hygiene and dotenv key checks
  live and are tested in the `reviewers` crate; `project env` covers key
  diffing without value output.
- `tree` command tests cover Unicode/ASCII rendering, hidden and directories-only
  filters, limits, sizes, metadata/stats, symlinks, argument errors, `--all`
  streaming with icons and language detection, JSON `truncated_by` reasons,
  extension/name/size filters, sorting, depth/file limits, root labels and size
  formats, `--details` inline details and JSON metadata, `--jsonl` streaming,
  `--jsonl` with `--size`, the `--json`/`--jsonl` conflict, and
  `--follow-symlinks` cycle reporting; scanning and text rendering themselves are
  tested in the `dirrs` crate.
- `release semver` argument handling and shared semver parsing.
- Catalog generation parity (`index.json` matches `xfetch-layer.json`) and JSON
  syntax.
- The layer does not have a separate tests crate; unit tests live in sibling
  `tests.rs` files declared by `#[cfg(test)] mod tests;`, with larger suites
  split under sibling `tests/` directories.

## CI

`.github/workflows/ci.yml` runs on Ubuntu, installs Rust stable with `rustfmt`
and `clippy`, and runs `scripts/ci.sh` using the published crates.io
dependencies (`xfetch-layer-api`, `reviewers`, `dirrs`) without local patches.
Tests run for pull requests targeting `dev` or `main` and for pushes to `main`;
only pushes to `main` also run `cargo build --release` to verify the release
binary. After the main job passes, a release job creates and pushes the
`vX.Y.Z` tag and a GitHub Release when that version is not tagged yet; repeated
pushes with the same version skip both.

`.github/workflows/security.yml` runs for pull requests targeting `dev` or
`main` and pushes to `main`, and runs `cargo audit` against the RustSec advisory
database.

The repository generates `index.json` from `xfetch-layer.json`; the CI check
fails if the committed index is out of date.

## Adding tests

- Put unit tests in a sibling `tests.rs` file declared from the module with
  `#[cfg(test)] mod tests;`.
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
