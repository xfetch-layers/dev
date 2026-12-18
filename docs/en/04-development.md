# Dev development

This page covers the day-to-day development workflow for the `dev` layer. The
architecture and module layout are documented in
[Layer structure](structure.md); this page focuses on building, testing and
extending the layer.

## Requirements

- Rust 1.97.0 or newer (`rust-version = "1.97.0"`).
- xfetch 1.0.5 or newer to install and run the layer.
- `git`, `cargo`, `rustfmt` and `clippy`.
- Python 3 for `scripts/generate_catalog.py`.

## Build and install locally

```bash
cargo build --release
xfetch layer install .
xfetch dev summary
```

`xfetch layer install .` builds the working tree and installs the native
binary. A catalog install by name only sees committed repository content.

During multi-repo development, point the crates at local checkouts with a
gitignored `.cargo/config.toml` (do not commit it: those relative paths do not
exist in CI or other clones):

```toml
[patch.crates-io]
xfetch-layer-api = { path = "../../api/crates/layer-api" }
reviewers = { path = "../../../rscluster/reviewers" }
dirrs = { path = "../../../rscluster/dirrs" }
```

The published dependencies are `xfetch-layer-api = "0.3.3"`,
`reviewers = "0.1.2"` and `dirrs = "0.1.0"` and CI uses them from crates.io
without patches. Use the gitignored `.cargo/config.toml` only while testing
unpublished local checkouts, then remove it before committing or pushing.

## Adding a feature

1. Create `src/features/<name>/mod.rs` with the `Feature` implementation and a
   `static FEATURE`. If the feature has subcommands, give each subcommand its
   own folder (`<subcommand>/mod.rs`).
2. Add `<name>` to `declare_features!` in `src/features/mod.rs`.
3. Keep each command in its own folder named after the command, with a
   `help.rs` and, when it has tests, a sibling `tests.rs` inside. Group helpers
   stay beside the command folders (`files.rs`, `paths.rs`); feature-wide
   helpers live at the feature root (`walk.rs`, `format.rs`, etc.). Shared flag
   parsing comes from `util::parse_json_args` and `util::is_help`
   (`src/features/util/args.rs`).
4. Add feature documentation in both languages at
   `docs/en/features/<name>.md` and `docs/es/features/<name>.md`, covering
   every subcommand's full command morphology, options, outputs and JSON
   contracts. Do not place Markdown files under `src/features/`.
5. Link the feature from `README.md`, `docs/README.md`,
   `02-usage.md`/`02-uso.md` and `03-feature-contracts.md`/
   `03-contratos-de-features.md`.
6. Add tests in a sibling `tests.rs` declared with `#[cfg(test)] mod tests;`
   and run `bash scripts/ci.sh`.

Do not edit `src/main.rs`, `src/features/layer.rs` or
`src/features/registry.rs` for a normal command feature.

## Adding a command to an existing feature

- Register the command in the feature's `mod.rs` dispatch/help.
- Implement the command in its own folder named after the command
  (`<command>/mod.rs`), with support modules inside when needed.
- Keep `--help` and `--json` behavior consistent with the rest of the feature.
- Extend `docs/en/features/<feature>.md` and `docs/es/features/<feature>.md`
  with the full command morphology, plus `02-usage.md`/`02-uso.md` and
  `03-feature-contracts.md`/`03-contratos-de-features.md`.
- Add unit tests for the new output and error paths.

## Dependency and module conventions

- One installable layer crate with feature-first modules under `src/features/`.
  Document format validators and line classification come from the external
  `reviewers` crate.
- `main.rs`, `layer.rs`, `feature.rs` and `registry.rs` stay thin.
- Feature modules own their parsing, output and tests.
- No Markdown files live under `src/`: feature documentation lives in
  `docs/en/features/` and `docs/es/features/`.
- One subcommand = one folder with its name; group helpers stay beside command
  folders and feature-wide helpers stay at the feature root.
- Shared helpers only go in `src/features/util/` when more than one feature
  needs them; split them by concern (`fs`, `semver`, `process`, ...).
- The layer stays offline and read-only unless a command explicitly states
  otherwise.

## Local validation

```bash
bash scripts/ci.sh
```

See [Testing](05-testing.md) for the individual commands and
[Release](06-release.md) for the release checklist.
