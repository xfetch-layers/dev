# Architecture and programming model

[Structure index](../structure.md) · [Español](../../es/structure/01-architecture.md)

This chapter defines the architectural constitution of the `dev` layer and the
structure every change follows. It adapts the internal code structure of the
`xfetch` core to an installable layer: one crate, vertical feature slices,
explicit command dispatch and delegated dependencies. The
[Target Structure Model](#target-structure-model) is the model every new
module, refactor and cleanup must follow; the current tree converges to it
progressively.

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

Features are modules in one crate. They are not independent layers and do not
have independent catalog entries. Adding a feature updates the same `dev`
layer. The layer keeps only its own CLI parsing, orchestration, bounded I/O and
presentation; reusable pure checks and tree primitives live in owned external
crates (`reviewers`, `dirrs`, `xfetch-layer-api`). Git state lives in the
separate `git` layer published from `xfetch-layers/git`; use `xfetch git ...`
for repository commands.

## Current baseline

- One installable native layer crate: `xfetch-layer-dev`, built from
  `src/main.rs`, Rust edition 2024, MSRV 1.97.0.
- `src/features/` contains the feature slices; `src/features/mod.rs`,
  `feature.rs`, `layer.rs`, `registry.rs` and `help.rs` form the thin protocol
  core.
- At this revision every `.rs` file under `src/` is at or under the 100-line
  target. No size exception is currently recorded.
- Reusable dependency boundaries:
  - `reviewers = "0.1.3"`: pure `std` document validators, diagnostics, line
    counting, links/anchors, Markdown headings, JSON Schema, changelog,
    EditorConfig, semver, plain-text hygiene, dotenv keys and import parsing;
    no I/O or filesystem access.
  - `dirrs = "0.1.2"`: directory tree scanning/visiting, tree models,
    metadata, stats, base text rendering and size formatting.
  - `xfetch-layer-api = "0.3.3"`: layer request/response protocol, `Feature`
    trait and layer command metadata.
- Production builds resolve dependencies from crates.io. Local workspace
  patches live only in a gitignored `.cargo/config.toml` and must not be
  committed.

## Why this model

- One install, one update, one version and one catalog entry (`dev`).
- Shared argument parsing, JSON output, progressive help and tests.
- Feature boundaries stay inside `src/features/`; reusable pure code lives in
  `reviewers`, `dirrs` or `xfetch-layer-api` instead of being copied between
  features.
- Files stay small and folders appear only when a real responsibility needs a
  split.
- The layer grows without multiplying repositories or install steps.

## Architectural Constitution

These rules are intentionally strict. If a change needs an exception, record
it in this chapter and add a follow-up item in
[05 Candidates and boundaries](05-candidates-and-boundaries.md) instead of
hiding it in code.

1. **Layer first, feature second.** `dev` is one layer and `src/features/` owns
   vertical slices (`project`, `tools`, `review`, `release`, `summary`,
   `check`, `tree`). Inside a slice, split by command or responsibility
   (`options/`, `text/`, `json/`, `files.rs`, `render.rs`, `validate.rs`), never
   by syntax layer ("all structs", "all functions"). Adding a developer feature
   adds a slice, docs, links and tests; it does not add a crate, repository or
   catalog entry unless it stops being a developer feature.

2. **One responsibility per file; 100-line target by default.** Keep each
   `.rs` file at a maximum of 100 physical lines (`wc -l`), including tests. A
   file that crosses 100 lines or mixes distinct workflows becomes a folder
   with the same name: `foo.rs` becomes `foo/mod.rs` plus focused child files.
   Only unavoidable structural boilerplate (large imports, derive/table data,
   embedded or generated data) may exceed 100 lines, and the exception is
   recorded in this chapter; logic-heavy files must be split. Tests live next
   to the module in `tests.rs` or `tests/`.

3. **Recursive responsibility split; depth follows need.** If a child file
   grows again, repeat the same move inside that folder: `foo/bar.rs` becomes
   `foo/bar/mod.rs` plus responsibility-focused children. There is no fixed
   depth limit; nested folders appear only when splitting a real file or
   responsibility, never pre-created empty levels. Folder names describe the
   responsibility (`options`, `parse`, `flags`, `traversal`, `filters`,
   `render`, `json`, `validate`, `run`, `tests`, ...), not generic catch-alls
   such as `utils` or `misc`.

4. **`mod.rs` is a facade.** It declares submodules and re-exports only the
   narrow layer-internal surface other modules need. It keeps wiring and tiny
   glue, not business logic. A feature `mod.rs` owns the `Feature`
   implementation, first-argument dispatch and feature-level help; group
   facades only declare submodules and curated `pub(crate) use` re-exports.
   Command paths stay stable when implementations split, so refactors remain
   local.

5. **Visibility is a boundary.** Default to private. Use `pub(super)` for
   parent/sibling helpers and `pub(crate)` only for the actual internal API
   shared across modules or features. Do not widen visibility just because the
   crate is binary-only. A feature must not reach into another feature's
   private submodules; shared seams are curated `pub(crate)` functions such as
   `project::walk`, `project::languages`, `project::detect_project` or
   `review::lines::summary`.

6. **Dependencies point inward and stay inside the layer.** The expected
   direction is `main -> features::layer/registry -> feature execute -> command
   modules -> support modules`. Command orchestration calls parsing,
   collection, validation and rendering helpers; helpers do not call back into
   command dispatch or the layer protocol. Within a feature, `run`/`execute`
   composes small modules; lower support modules stay portable and do not
   import `layer.rs`, `FeatureResult` or CLI output helpers unless they are part
   of the presentation/result contract. Cross-cutting pure logic belongs in
   `reviewers`/`dirrs`; layer protocol belongs in `xfetch-layer-api`.

7. **Model, I/O and rendering are separated.** Commands collect filesystem or
   process data, build a small model/DTO and then render text, JSON or JSONL.
   Feature modules own bounded filesystem/process collection; validators in
   `reviewers` are pure and never perform I/O; `dirrs` owns tree scanning,
   streaming visits, metadata, stats and base tree rendering; `tree` owns CLI
   parsing plus text, JSON and JSONL presentation. `layer.rs` handles the
   layer protocol and hooks, not domain logic. No renderer performs hidden
   probes.

8. **Errors funnel through the layer protocol.** Internal helpers return
   `Result<T, String>` or domain results; feature `Feature::run` returns
   `Result<FeatureResult, String>`; `layer.rs` maps results to `LayerResponse`
   and exit codes. Validators return exit code `2` when validation fails.
   Features do not call `process::exit`, and pure validators do not print.
   stdout carries command results; diagnostics stay on stderr.

9. **Platform and IO details stay at edges and in dependencies.** Unlike the
   core binary, `dev` has no `platform/` folder. OS differences come from the
   owned dependencies (`dirrs`, `reviewers`, `xfetch-layer-api`) or minimal
   `#[cfg(...)]` helpers at the edge of `util/` and tool discovery
   (`util/fs.rs`, `util/process/executable.rs`, `util/toolchain/versions.rs`,
   `tools/versions/catalog.rs`). Feature logic stays portable. File reads and
   subprocess output are bounded; network access is forbidden unless a command
   explicitly documents it; the layer stays read-only unless a command
   explicitly states otherwise.

10. **Pure reusable logic moves to owned dependency crates.** Document format
    validation, diagnostics, line counting, link/import extraction, Markdown
    TOC, JSON Schema, changelog, EditorConfig, semver, plain-text hygiene and
    dotenv keys live in `reviewers`. Tree scanning/visits/models/metadata/
    stats/base rendering live in `dirrs`. Layer request/response and the
    `Feature` contract live in `xfetch-layer-api`. The layer owns CLI parsing,
    feature orchestration, bounded I/O and text/JSON/JSONL output. Do not
    duplicate pure logic in features and do not add filesystem I/O to
    `reviewers`; release dependency changes independently when their API
    changes.

11. **Security and limits are explicit.** Never print secrets (including
    values from `.env` files). Validate paths and arguments before reading.
    Layer hooks are opt-in; `post_render` appends only the `review lines`
    summary through `reviewers::count`. Counting and traversal are unlimited by
    default; any cap is an explicit, documented opt-in flag (`--limit`,
    `--max-files`, `--max-depth`, `--max-line`, ...) rather than a hidden
    constant. Remaining safety guards (per-file read limits, bounded subprocess
    capture, binary/UTF-8 skips) stay documented and must never make a command
    silently claim complete results.

12. **Features are additive and layer-scoped.** Adding a feature or command
    stays inside `src/features/`, updates both feature docs
    (`docs/en/features/` and `docs/es/features/`), links and tests. Do not edit
    `src/main.rs`, `src/features/layer.rs` or `src/features/registry.rs` for a
    normal command. Keep published dependency versions in `Cargo.toml` and use
    local patches only in gitignored `.cargo/config.toml`.

13. **Tests travel with the code.** Unit tests live next to the module in a
    sibling `tests.rs` or `tests/` subtree; large suites split cases by concern
    under `tests/` while `tests.rs` stays the module entry. Layer protocol and
    progressive-help contracts live under `src/features/layer/tests/`. Inline
    test modules are not used. Refactors preserve coverage and keep the full
    gate green (`cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D
    warnings`, `cargo test`).

Known debt, candidates and cross-layer boundaries are tracked in
[05 Candidates and boundaries](05-candidates-and-boundaries.md).

## Target Structure Model

This model is the structure definition to follow from today onward. Every new
module, refactor and cleanup follows these rules. Convergence is progressive:
apply the model when touching an area; do not create empty folders or do a
big-bang rewrite.

### Recursive split by responsibility

- A folder owns one responsibility; a nested folder owns one subresponsibility
  with a concrete name.
- When a file has more than 100 lines or mixes workflows, replace it with a
  folder of the same name: `options.rs` becomes `options/mod.rs` plus files
  split by responsibility (`parse.rs`, `flags.rs`, `traversal.rs`,
  `filters.rs`, `display_options.rs`, `values.rs`).
- Inside that folder, `mod.rs` is only a facade: declare submodules and
  re-export the narrow surface; no business logic.
- If one of the new files grows over 100 lines, split it the same way inside
  its own folder; recursion continues at any depth as needed.
- Subfolders are created only when there is real content to split; no empty
  levels or speculative nesting.
- Exceptions above 100 lines are only for structural boilerplate or
  generated/embedded data and must be justified and recorded in this chapter;
  logic-heavy files must be split.

Current example of the shape (`src/features/tree/`):

```text
src/features/tree/
├── mod.rs          facade: Feature impl + dispatch
├── help.rs         command usage and options
├── options/
│   ├── mod.rs      Options struct + parse entry
│   ├── parse.rs    argument loop + validation
│   ├── flags.rs    boolean flags
│   ├── traversal.rs --limit/--max-files/--max-depth
│   ├── filters.rs  extension/name/size filters
│   ├── display_options.rs --sort/--root-label/--size-format
│   └── values.rs   shared value parsers
├── scan.rs         Options -> dirrs::Options
├── text/
│   ├── mod.rs      text dispatch
│   ├── stream.rs   streaming text output
│   └── custom.rs   icons/details custom tree renderer
├── json/
│   ├── mod.rs      JSON model
│   ├── jsonl.rs    streaming JSONL records + summary
│   ├── jsonl_entries.rs entry records from tree model
│   └── shared.rs   shared JSON value helpers
├── display.rs      icons and inline entry suffixes
├── summary.rs      stats/metadata/errors blocks
├── time.rs         Unix/UTC formatting
└── tests.rs        module test entry
    └── tests/      focused cases by concern
```

### Tests siblings

Unit tests live beside the module in a sibling `tests.rs` or `tests/` folder,
never in inline modules. A module that becomes a folder keeps its tests in the
same folder (`tests.rs` or `tests/`). Layer protocol, help precedence and
cross-feature contract tests live in `src/features/layer/tests/`; there is no
separate crate-level test tree in this layer. Fixtures stay small and local to
the tests that own them.

### No Markdown in `src/`

Source files contain code comments and doc comments only. Design, usage and
maintenance documentation lives under `docs/en/` and `docs/es/`; no Markdown
file lives under `src/`.

### Platform and dependency boundaries

`dev` has no platform module map. OS-specific behavior is delegated to the
owned crates (`dirrs` for filesystem/tree behavior, `reviewers` for pure text
rules, `xfetch-layer-api` for protocol) or isolated to minimal `#[cfg(...)]`
helpers in `util/` and tool discovery. Feature folders contain no platform
subfolders and no OS-specific business logic. This keeps features portable and
keeps the layer focused on CLI orchestration and presentation.

The same principle applies to validation and tree internals: if a helper is
pure and reusable across layers, move it to its owned dependency crate instead
of growing a feature-local `utils` module. If it needs I/O to execute, it stays
in the feature's bounded collection layer and is injected into pure helpers.

### Documentation layout (target)

```text
docs/
├── README.md                 bilingual documentation index
├── en/
│   ├── structure.md          English structure map
│   ├── structure/
│   │   ├── 01-architecture.md
│   │   ├── 02-code-layout.md
│   │   ├── 03-layer-and-release.md
│   │   ├── 04-development.md
│   │   └── 05-candidates-and-boundaries.md
│   └── features/             one full-morphology file per feature
└── es/
    ├── estructura.md         Spanish structure map (mirror)
    ├── structure/            Spanish chapters (mirror, same filenames)
    └── features/             Spanish feature files (mirror)
```

- `docs/README.md` indexes both languages.
- English pages are the authoring source; Spanish pages mirror them under
  `es/` with the same chapter and feature filenames.
- Structure chapters hold the model, current layout, layer/release contract,
  development workflow and pending boundaries. Feature docs hold command
  morphology, options, outputs and JSON contracts.
- One fact, one home: structure chapters describe architecture and link to
  feature docs for flags and contracts; feature docs link to each other by
  relative filename; no Markdown lives under `src/`.

## Command execution and data flow

1. `main` calls `features::run()`; `features::layer` reads the `LayerRequest`,
   handles `describe`, `pre_fetch` and `post_render`, and dispatches to the
   feature registry.
2. A feature `execute` function handles `-h`/`help`, parses the first
   positional action, and calls the matching command module.
3. Command modules parse their own options, resolve paths against the request
   `cwd` and validate arguments before I/O.
4. Collection modules perform bounded filesystem/process reads; pure text
   checks go to `reviewers`; tree scanning/visiting and base rendering go to
   `dirrs`.
5. Commands build a small model/DTO and render text, JSON or JSONL.
6. `FeatureResult` carries the exit code and stdout; diagnostics stay on
   stderr. `layer.rs` maps the result to `LayerResponse`.
7. When the layer is configured with the `post_render` hook, `layer.rs`
   appends the aggregate `review lines` summary (`code: N`, `comments: N`) to
   the rendered output using `reviewers::count`.

This is not a ports-and-adapters or clean-architecture setup: there is no
domain/application/infrastructure layering. It is a **feature-first modular
monolith with module façades and explicit command dispatch**, with code and
feature documentation kept in separate trees and reusable pure logic delegated
to owned dependency crates.
