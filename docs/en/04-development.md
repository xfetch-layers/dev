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

During multi-repo development, point the API crate at a local checkout with a
gitignored `.cargo/config.toml`:

```toml
[patch.crates-io]
xfetch-layer-api = { path = "../../api/crates/layer-api" }
```

The published dependency is `xfetch-layer-api = "0.3.3"`.

## Adding a feature

1. Create `src/features/<name>/mod.rs` with the `Feature` implementation and a
   `static FEATURE`. If the feature has subcommands, give each subcommand its
   own folder (`<subcommand>/mod.rs`).
2. Add `<name>` to `declare_features!` in `src/features/mod.rs`.
3. Keep each command in its own folder named after the command, with short
   support modules inside. Group helpers stay beside the command folders
   (`args.rs`, `files.rs`, `paths.rs`); feature-wide helpers live at the feature
   root (`walk.rs`, `format.rs`, etc.).
4. Add a feature README and link it from `docs/README.md`.
5. Add tests next to the module and run `bash scripts/ci.sh`.
6. Add the feature to the documentation (`02-usage`, `03-feature-contracts`).

Do not edit `src/main.rs`, `src/features/layer.rs` or
`src/features/registry.rs` for a normal command feature.

## Adding a command to an existing feature

- Register the command in the feature's `mod.rs` dispatch/help.
- Implement the command in its own folder named after the command
  (`<command>/mod.rs`), with support modules inside when needed.
- Keep `--help` and `--json` behavior consistent with the rest of the feature.
- Extend the feature README, `02-usage.md` and `03-feature-contracts.md`.
- Add unit tests for the new output and error paths.

## Dependency and module conventions

- One layer crate, feature-first modules under `src/features/`.
- `main.rs`, `layer.rs`, `feature.rs` and `registry.rs` stay thin.
- Feature modules own their parsing, output and tests.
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
