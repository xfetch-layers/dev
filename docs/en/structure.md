# Dev layer structure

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
`dev` layer. Git state lives in the separate `git` layer published from
`xfetch-layers/git`; use `xfetch git ...` for repository commands.

## Why this model

- One install, one update, one version.
- Shared argument parsing, JSON output, help and tests.
- No catalog noise: one entry, `dev`.
- Feature boundaries stay inside `src/features/`.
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
   `markdown.rs`, `versions.rs`) instead of a catch-all `utils` file.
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
monolith with module façades and explicit command dispatch**.

## Repository layout

```text
dev/
├── Cargo.toml
├── Cargo.lock
├── xfetch-layer.json
├── index.json
├── README.md
├── CHANGELOG.md
├── .gitignore
├── .github/workflows/ci.yml
├── scripts/
│   ├── generate_catalog.py
│   └── ci.sh
├── docs/
│   ├── README.md
│   ├── en/structure.md
│   └── es/estructura.md
└── src/
    ├── main.rs
    └── features/
        ├── mod.rs
        ├── feature.rs
        ├── layer.rs
        ├── registry.rs
        ├── util/
        │   ├── mod.rs
        │   ├── process.rs
        │   ├── fs.rs
        │   ├── toolchain.rs
        │   └── semver.rs
        ├── project/
        │   ├── mod.rs
        │   ├── walk.rs
        │   ├── format.rs
        │   ├── detect/
        │   │   └── mod.rs
        │   ├── scripts/
        │   │   ├── mod.rs
        │   │   ├── types.rs
        │   │   ├── detect.rs
        │   │   └── render.rs
        │   ├── languages/
        │   │   ├── mod.rs
        │   │   ├── language.rs
        │   │   ├── classify.rs
        │   │   ├── stats.rs
        │   │   └── render.rs
        │   ├── frameworks/
        │   │   ├── mod.rs
        │   │   ├── options.rs
        │   │   ├── scan.rs
        │   │   ├── matchers.rs
        │   │   ├── render.rs
        │   │   ├── catalog/
        │   │   │   ├── mod.rs
        │   │   │   ├── frontend.rs
        │   │   │   ├── backend/
        │   │   │   │   ├── mod.rs
        │   │   │   │   ├── node.rs
        │   │   │   │   ├── rust.rs
        │   │   │   │   ├── python.rs
        │   │   │   │   ├── jvm.rs
        │   │   │   │   ├── other.rs
        │   │   │   │   └── go.rs
        │   │   │   ├── mobile.rs
        │   │   │   ├── desktop.rs
        │   │   │   ├── ml.rs
        │   │   │   ├── ui.rs
        │   │   │   ├── build.rs
        │   │   │   └── testing.rs
        │   │   └── manifests/
        │   │       ├── mod.rs
        │   │       ├── json.rs
        │   │       ├── cargo.rs
        │   │       ├── python.rs
        │   │       ├── go.rs
        │   │       └── ruby.rs
        │   ├── health/
        │   │   ├── mod.rs
        │   │   ├── args.rs
        │   │   ├── files.rs
        │   │   ├── doctor/mod.rs
        │   │   ├── readme/mod.rs
        │   │   ├── license/mod.rs
        │   │   ├── editorconfig/mod.rs
        │   │   └── structure/mod.rs
        │   ├── hygiene/
        │   │   ├── mod.rs
        │   │   ├── args.rs
        │   │   ├── gitignore/mod.rs
        │   │   ├── todo/mod.rs
        │   │   └── size/mod.rs
        │   └── ecosystem/
        │       ├── mod.rs
        │       ├── args.rs
        │       ├── paths.rs
        │       ├── container/mod.rs
        │       ├── workspace/mod.rs
        │       ├── deps/mod.rs
        │       └── ci/mod.rs
        ├── tools/
        │   ├── mod.rs
        │   ├── args.rs
        │   ├── versions/mod.rs
        │   ├── env/mod.rs
        │   └── toolchain/mod.rs
        ├── review/
        │   ├── mod.rs
        │   ├── markdown.rs
        │   ├── doc/mod.rs
        │   ├── links/
        │   │   ├── mod.rs
        │   │   ├── files.rs
        │   │   └── targets.rs
        │   ├── shell/mod.rs
        │   ├── changelog/
        │   │   ├── mod.rs
        │   │   └── validate.rs
        │   ├── toc/mod.rs
        │   ├── schema/
        │   │   ├── mod.rs
        │   │   └── validate.rs
        │   └── parser/
        │       ├── mod.rs
        │       ├── json.rs
        │       ├── jsonc.rs
        │       ├── toml.rs
        │       └── markdown.rs
        ├── release/
        │   ├── mod.rs
        │   ├── args.rs
        │   ├── check/mod.rs
        │   ├── semver/mod.rs
        │   └── versions.rs
        ├── summary/
        │   └── mod.rs
        └── check/
            ├── mod.rs
            ├── detect.rs
            └── render.rs
```

### `src/main.rs`

The entry point only calls `features::run()`. It contains no protocol,
argument parsing or feature logic.

### `src/features/`

`src/features/mod.rs` is the single layer export. The `declare_features!` macro
declares the feature modules and builds the registry from one list.

- `feature.rs` defines the internal `Feature` trait: `name`, `summary`, `run`
  and `describe`.
- `layer.rs` reads `LayerRequest`, handles `command`, `describe`,
  `pre_fetch` and `post_render`, dispatches features, owns the top-level help
  and writes one `LayerResponse`.
- `registry.rs` resolves a feature by name.

Each feature is a folder with its own module tree and tests. Command modules
keep argument parsing, text output, optional JSON output and feature help
together; shared helpers follow the module-per-responsibility convention
described above.

Examples of the split:

- `project/health/`, `project/hygiene/` and `project/ecosystem/` group commands
  by concern; every command has its own folder (`doctor/`, `size/`, `workspace/`,
  ...) and group helpers (`args`, `files`, `paths`) stay at the group root.
  `walk.rs` and `format.rs` live at `project/` because several subfeatures share
  them.
- `project/scripts/`, `project/languages/` and `project/frameworks/` live
  directly under `project/` because they are project inventories, and give each
  subfeature a folder named after its command with support modules inside
  (`types`, `classify`, `detect`, `render`, `options`, `catalog`, `manifests`,
  `scan`, ...).
- `release/` splits the feature shell, `check/`, `semver/` and the version
  reader helpers (`args`, `versions`).
- `review/` gives every subcommand its own folder (`doc/`, `links/`, `shell/`,
  `changelog/`, `toc/`, `schema/`); validators live in `validate.rs`, while
  `markdown.rs` and `parser/` hold shared helpers.
- `tools/` gives `versions`, `env` and `toolchain` their own folders plus a
  shared `args.rs`; `check/` splits detection (`detect.rs`) from rendering
  (`render.rs`).

Current features:

| Module | Command | Purpose |
| --- | --- | --- |
| `project/` | `xfetch dev project` | Detection, health checks, hygiene and ecosystem facts |
| `tools/` | `xfetch dev tools` | Tool versions, environment and toolchain pins |
| `review/` | `xfetch dev review` | Documents, links, shell, changelogs, TOC and schemas |
| `release/` | `xfetch dev release` | Release preflight and version consistency |
| `summary/` | `xfetch dev summary` | Project and tool overview |
| `check/` | `xfetch dev check` | Detect and run formatters, linters and tests |

## Candidate developer utilities

Read-only, offline additions that fit the `dev` layer and do **not** overlap
the `security` layer. They keep the feature contract (`--help`, `--json` where
structured, bounded IO, no network, no secrets) and exit with code `2` on
validation errors.

| Candidate | Command | Why it fits |
| --- | --- | --- |
| Environment key diff | `xfetch dev project env` | Compare keys across `.env`, `.env.example` and `.env.sample`; report missing/extra keys, never values. |
| Script inventory | `xfetch dev project tasks` | List `package.json` scripts, Makefile targets, justfile/Taskfile tasks and Cargo aliases. |
| File hygiene | `xfetch dev review file-hygiene` | Trailing whitespace, CRLF, missing final newline, BOM and long lines. |
| Merge markers | `xfetch dev review conflicts` | Detect leftover `<<<<<<<` / `>>>>>>>` markers in tracked files. |
| Tool doctor | `xfetch dev tools doctor` | Compare toolchain pins and CI requirements against installed tools. |
| Release notes | `xfetch dev release notes` | Draft notes from conventional commits since the last tag. |
| Exposed ports | `xfetch dev project ports` | Read `EXPOSE` and Compose `ports` entries from container files. |
| CI explain | `xfetch dev ci explain` | Summarize workflow jobs, matrix and triggers from local files. |

### Boundary with the `security` layer

The `security` layer owns inventory collection, OpenSSH signing/verification,
report comparison and file metadata (permissions, owner, mode, inode, sizes,
timestamps). Hashing, manifest generation, secret scanning and SSH key handling
also belong there. `dev` may point at files but must not read secrets, hash or
sign artifacts, or report security metadata, so those candidates are
deliberately excluded from this list.

## Layer manifest

`xfetch-layer.json` at the repository root:

```json
{
  "manifest_version": 1,
  "name": "dev",
  "version": "0.2.0",
  "description": "Developer workflow toolkit for xfetch",
  "kind": "layer",
  "runtime": "native",
  "entry": "run",
  "sdk_version": "0.3.3",
  "min_xfetch_version": "1.0.5",
  "limits": {
    "timeout_ms": 30000,
    "memory_mb": 64,
    "output_kb": 128,
    "host_call_kb": 64
  }
}
```

The directory name, manifest name, install name and binary name all use `dev`:

```text
xfetch-layer-dev
```

## Catalog entry

`index.json` contains exactly one entry:

```json
{
  "schema_version": 1,
  "catalog_version": "0.2.0",
  "entries": [
    {
      "name": "dev",
      "description": "Developer workflow toolkit for xfetch",
      "version": "0.2.0",
      "kind": "layer",
      "runtime": "native",
      "path": ".",
      "install": "dev",
      "sdk_version": "0.3.3",
      "min_xfetch_version": "1.0.5"
    }
  ]
}
```

`path` is `.` because the repository root is the layer source.

Generate it with:

```bash
python3 scripts/generate_catalog.py
python3 scripts/generate_catalog.py --check
```

## Adding a feature

1. Create `src/features/<name>/mod.rs` with its `Feature` implementation and
   `static FEATURE`. If the feature has subcommands, create one folder per
   subcommand named after it (`<subcommand>/mod.rs`).
2. Add `<name>` to `declare_features!` in `src/features/mod.rs`.
3. Add its feature README and link it from `README.md` and this file.
4. Add tests.
5. Run `bash scripts/ci.sh`.

Do not edit `src/main.rs`, `src/features/layer.rs` or
`src/features/registry.rs` for a normal command feature. Do not add a new
catalog entry and do not split the feature into another repository unless it
stops being a developer feature.

## Feature contracts

Every feature should:

- accept `--help`;
- support `--json` when it produces structured data;
- print human-readable text by default;
- keep stdout for the result and stderr for diagnostics;
- return a non-zero exit code for invalid input when it is a validator;
- bound file reads and subprocess output;
- avoid network access unless explicitly required;
- not read secrets.

## The `review` feature

The review feature groups document checks:

```text
xfetch dev review doc <path> [--format auto|json|jsonc|toml|markdown]
xfetch dev review links <path>
xfetch dev review shell <path>... [--shell bash|sh|zsh]
xfetch dev review changelog [path]
xfetch dev review toc <path> [--check]
xfetch dev review schema check <doc> --schema <file>
```

Every command accepts `--json` and exits with code `2` on validation errors.

Formats:

- `auto`: infer from `.json`, `.jsonc`, `.toml`, `.md` or `.markdown`;
- `json`: strict JSON;
- `jsonc`: JSON with comments;
- `toml`: TOML;
- `markdown`: balanced fenced code blocks, ATX heading spacing and control
  characters.

Invalid documents exit with code `2`. The JSON report is:

```json
{
  "path": "README.md",
  "format": "markdown",
  "valid": false,
  "errors": ["line 2: unclosed fenced code block"]
}
```

The Markdown check is intentionally structural, not a full CommonMark lint.

## Validation

```bash
bash scripts/ci.sh
```

It runs:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
python3 scripts/generate_catalog.py --check
python3 -m json.tool index.json
```

## Local install

```bash
cargo build
xfetch layer install .
xfetch git --short
```

The direct path uses the working tree. A catalog install by name uses
`XFETCH_LAYER_REPO` and only sees committed repository content.

## Dependency model

`Cargo.toml` declares the published version:

```toml
[dependencies]
xfetch-layer-api = "0.3.3"
```

Local development uses a gitignored `.cargo/config.toml`:

```toml
[patch.crates-io]
xfetch-layer-api = { path = "../../api/crates/layer-api" }
```

CI generates the same patch from a sibling API clone. When
`xfetch-layer-api` 0.3.3 is published, the patch is no longer required.

## Release

1. Bump `version` in `Cargo.toml` and `xfetch-layer.json`.
2. Update `CHANGELOG.md`.
3. Regenerate `index.json`.
4. Run `bash scripts/ci.sh`.
5. Tag and publish from the category repository.
6. Ensure the `dev` route in `xfetch-layers/catalog` points at this repository.
