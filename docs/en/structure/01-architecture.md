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
xfetch dev tree src
```

The features are modules in one crate. They are not independent layers and do
not have independent catalog entries. Adding a feature means updating the same
`dev` layer. Pure text checks come from the external `reviewers` crate
([rscluster/reviewers](https://github.com/rscluster/reviewers)): document format
validators and structured diagnostics, generic code/comment line counting, link
extraction and anchors, Markdown headings, JSON Schema instance validation,
Keep a Changelog and EditorConfig semantic validation, file-oriented plain-text
hygiene and dotenv key extraction. It is a dependency-free
library with no IO, declared as `reviewers = "0.1.3"` from crates.io for
production and released builds; local development may temporarily point at a
workspace checkout whose path depends on the workspace layout. When the
layer is configured with the `post_render` hook, `layer.rs` appends the
`review lines` summary (`code: N` and `comments: N`) to the rendered output
using the same `reviewers::count` primitive. Directory tree scanning, streaming
visits, the tree model, metadata/stats and base text rendering come from the
external `dirrs` crate (`scan`, `visit`, `Tree`, `Entry`, `render_text_with`,
`format_size`); the `tree` slice owns CLI parsing and text (including
`--details`), JSON and JSONL rendering. `reviewers` remains a pure in-memory
library with no filesystem access and is unchanged. Git state lives in the
separate `git`
layer published from `xfetch-layers/git`; use `xfetch git ...` for repository
commands.

## Why this model

- One install, one update, one version.
- Shared argument parsing, JSON output, help and tests.
- No catalog noise: one entry, `dev`.
- Feature boundaries stay inside `src/features/`; reusable pure code lives in
  the external `reviewers` crate.
- The layer can grow without multiplying repositories or install steps.

## Architecture and design pattern

The layer is a pragmatic **modular monolith** organized **feature-first**
(package-by-feature, not package-by-layer). Each top-level directory under
`src/features/` is a vertical slice that owns the commands, parsing, IO and
output for one developer domain. Adding a feature adds a slice; it does not add
a crate, a repository or a catalog entry.

Inside a slice the code follows four ideas:

1. **Module façade.** A feature folder exposes a small, stable surface from its
   `mod.rs`. The feature `mod.rs` owns the `Feature` implementation, command
   dispatch and feature-level help. Group façades such as `health/mod.rs` only
   declare submodules and re-export the items other code may use with
   `pub(crate) use`; feature modules re-export only their curated entry points.
   Command paths stay stable even when the implementation is split, so refactors
   remain local.
2. **One responsibility per module.** Each subcommand lives in its own folder
   named after the command (`doctor/mod.rs`, `container/mod.rs`, `check/mod.rs`,
   ...), with short support modules inside when needed (`detect.rs`,
   `render.rs`, `options.rs`). Pure text validation is delegated to the
   `reviewers` crate. Helpers shared by sibling commands
   stay beside those folders (`files.rs`, `paths.rs`); helpers shared across
   the whole feature live at the feature root (`walk.rs`, `format.rs`,
   `versions.rs`) instead of a catch-all `utils` file. Cross-feature CLI flag
   parsing lives in `util/args.rs`.
3. **Command pattern.** Every feature implements the `Feature` trait (`name`,
   `summary`, `run`, `describe`) and exposes a `static FEATURE`. The feature
   `execute` function parses the first argument and dispatches to the matching
   subcommand; `describe` returns the `LayerCommand` metadata used for `--help`
   and the layer registry, and reuses `summary()` as its description. Help is
   progressive: `xfetch dev --help` lists features, a feature help lists its
   commands and a command help lists only that command's usage and options.
4. **Collect → model → render.** Data collection (filesystem, bounded
   subprocesses) is separated from parsing and from presentation. Commands build
   a small model/DTO and then render it as text or JSON. Parsers and
   validators are isolated from IO.

Conventions:

- Tests are co-located with the module they exercise in a sibling `tests.rs`
  file declared by `#[cfg(test)] mod tests;`. Inline test modules are not used.
- Help text is separated per level in `help.rs` files: `features/help.rs` for
  the layer, `<feature>/help.rs` for a feature and `<command>/help.rs` for a
  command. Command modules own parsing/dispatch and call their `help.rs`.
- **Code stays free of Markdown.** Feature documentation lives in
  `docs/en/features/<feature>.md` and `docs/es/features/<feature>.md`; no
  `.md` files live under `src/`.
- **One subcommand = one folder with its name.** The command folder contains
  `mod.rs` plus its support modules; the module facade stays at the feature or
  group level.
- Limits and constants live in the module that owns them.
- `main.rs`, `layer.rs`, `registry.rs` and `feature.rs` stay thin; feature code
  does not edit them for a normal command.
- `util/` is itself split by concern (`args`, `process`, `fs`, `toolchain`,
  `semver`) and re-exported through a façade, so call sites still use
  `util::project_root`, `util::parse_json_args` and similar paths. The shared
  `--json`/help argument parser lives in `util/args.rs` for commands with only
  JSON/help flags; commands with extra options handle them locally using
  `util::is_help` and the same conventions.

This is not a ports-and-adapters or clean-architecture setup: there is no
domain/application/infrastructure layering. It is a **feature-first modular
monolith with module façades and explicit command dispatch**, with code and
feature documentation kept in separate trees.
