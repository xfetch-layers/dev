# Dev layer structure

## One repository, one layer, many features

`xfetch-layers/dev` is a **single layer**. It is installed once:

```bash
xfetch layer install dev
```

and exposes a set of developer features:

```bash
xfetch dev git
xfetch dev project
xfetch dev tools
xfetch dev review doc <path> [--format ...]
```

The features are modules in one crate. They are not independent layers and do
not have independent catalog entries. Adding a feature means updating the same
`dev` layer.

## Why this model

- One install, one update, one version.
- Shared argument parsing, JSON output, help and tests.
- No catalog noise: one entry, `dev`.
- Feature boundaries stay inside `src/features/`.
- The layer can grow without multiplying repositories or install steps.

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
        ├── git/
        │   └── mod.rs
        ├── project/
        │   └── mod.rs
        ├── tools/
        │   └── mod.rs
        └── review/
            ├── mod.rs
            ├── doc.rs
            └── parser/
                ├── mod.rs
                ├── json.rs
                ├── jsonc.rs
                ├── toml.rs
                └── markdown.rs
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

Each feature is a folder with its own module and tests:

- argument parsing;
- text output;
- optional JSON output;
- feature help;
- tests.

`review/` keeps the document command in `doc.rs` and splits the format
validators under `review/parser/` (`json`, `jsonc`, `toml`, `markdown`).

Current features:

| Module | Command | Purpose |
| --- | --- | --- |
| `git/` | `xfetch dev git` | Repository, branch, commit, status and upstream |
| `project/` | `xfetch dev project` | Markers, languages and package managers |
| `tools/` | `xfetch dev tools` | Installed tool versions |
| `review/` | `xfetch dev review doc` | Validate documents |

## Layer manifest

`xfetch-layer.json` at the repository root:

```json
{
  "manifest_version": 1,
  "name": "dev",
  "version": "0.1.0",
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
  "catalog_version": "0.1.0",
  "entries": [
    {
      "name": "dev",
      "description": "Developer workflow toolkit for xfetch",
      "version": "0.1.0",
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
   `static FEATURE`.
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

## The `review doc` feature

```bash
xfetch dev review doc <path> [--format auto|json|jsonc|toml|markdown] [--json]
```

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
xfetch dev git --short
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
