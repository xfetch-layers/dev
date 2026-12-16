# Architecture

[Structure index](../structure.md) · [Español](../../es/structure/01-architecture.md)

## One repository, one layer, many features

`xfetch-layers/dev` is a **single layer**. It is installed once:

```bash
xfetch layer install dev
```

and exposes a set of developer features:

```bash
xfetch dev project
xfetch dev tools
xfetch dev review doc <path> [--format ...]
xfetch dev release check
xfetch dev summary
xfetch dev check
```

The features are modules in one crate. They are not independent layers and do
not have independent catalog entries. Adding a feature means updating the same
`dev` layer. Pure `std` document format validators live in `libs/reviewers`, a
dependency-free workspace member with no IO. The layer declares
`reviewers = "0.1.0"` as if published, with a temporary `[patch.crates-io]`
pointing to the local workspace copy; the crate can move to its own repository
and be published to crates.io without touching the feature code. Git state lives in the separate `git` layer published
from `xfetch-layers/git`; use `xfetch git ...` for repository commands.

## Why this model

- One install, one update, one version.
- Shared argument parsing, JSON output, help and tests.
- No catalog noise: one entry, `dev`.
- Feature boundaries stay inside `src/features/`; reusable pure code lives in
  `libs/`.
- The layer can grow without multiplying repositories or install steps.

## Architecture and design pattern

The layer is a pragmatic **modular monolith** organized **feature-first**
(package-by-feature, not package-by-layer). Each top-level directory under
`src/features/` is a vertical slice that owns the commands, parsing, IO and
output for one developer domain. Adding a feature adds a slice; it does not add
a crate, a repository or a catalog entry.

Inside a slice the code follows four ideas:

1. **Module façade.** A feature folder exposes a small, stable surface from its
   `mod.rs`. `mod.rs` only declares submodules and re-exports the items other
   code may use with `pub(crate) use`. Command paths stay stable even when the
   implementation is split, so refactors remain local.
2. **One responsibility per module.** Each subcommand lives in its own folder
   named after the command (`doctor/mod.rs`, `container/mod.rs`, `check/mod.rs`,
   ...), with short support modules inside when needed (`validate.rs`,
   `detect.rs`, `render.rs`, `options.rs`). Helpers shared by sibling commands
   stay beside those folders (`args.rs`, `files.rs`, `paths.rs`); helpers shared
   across the whole feature live at the feature root (`walk.rs`, `format.rs`,
   `versions.rs`) instead of a catch-all `utils` file.
3. **Command pattern.** Every feature implements the `Feature` trait (`name`,
   `summary`, `run`, `describe`) and exposes a `static FEATURE`. The feature
   `execute` function parses the first argument and dispatches to the matching
   subcommand; `describe` returns the `LayerCommand` metadata used for `--help`
   and the layer registry.
4. **Collect → model → render.** Data collection (filesystem, bounded
   subprocesses) is separated from parsing and from presentation. Commands build
   a small model/DTO and then render it as text, `--short` or JSON. Parsers and
   validators are isolated from IO.

Conventions:

- Tests are co-located with the module they exercise in `#[cfg(test)] mod tests`.
- **Code stays free of Markdown.** Feature documentation lives in
  `docs/en/features/<feature>.md` and `docs/es/features/<feature>.md`; no
  `.md` files live under `src/`.
- **One subcommand = one folder with its name.** The command folder contains
  `mod.rs` plus its support modules; the module facade stays at the feature or
  group level.
- Limits and constants live in the module that owns them.
- `main.rs`, `layer.rs`, `registry.rs` and `feature.rs` stay thin; feature code
  does not edit them for a normal command.
- `util/` is itself split by concern (`process`, `fs`, `toolchain`, `semver`)
  and re-exported through a façade, so call sites still use
  `util::project_root` and similar paths.

This is not a ports-and-adapters or clean-architecture setup: there is no
domain/application/infrastructure layering. It is a **feature-first modular
monolith with module façades and explicit command dispatch**, with code and
feature documentation kept in separate trees.
