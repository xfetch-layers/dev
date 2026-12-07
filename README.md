# xfetch dev layer

One installable developer toolkit for xfetch.

This repository is a **single layer**, not a catalog of independent developer
layers. It is installed once and exposes a set of developer features through
subcommands:

```bash
xfetch layer install dev

xfetch dev git
xfetch dev project
xfetch dev tools
xfetch dev review doc README.md --format markdown
```

The layer binary is `xfetch-layer-dev`. Each feature lives in its own folder
under `src/features/`, so the feature boundary is explicit while the crate
still shares argument parsing, JSON output, help and tests.

The document parser is further split under
`src/features/review/parser/` by format.

## Features

| Command | Purpose |
| --- | --- |
| `xfetch dev git` | Repository, branch, commit, status and upstream context |
| `xfetch dev project` | Project markers, languages and package managers |
| `xfetch dev tools` | Installed tool versions |
| `xfetch dev review doc <path>` | Validate JSON, JSONC, TOML or Markdown documents |

Each feature owns its help:

```bash
xfetch dev --help
xfetch dev git --help
xfetch dev review doc --help
```

## Review documents

```bash
xfetch dev review doc README.md
xfetch dev review doc Cargo.toml --format toml
xfetch dev review doc config.jsonc --format jsonc
xfetch dev review doc package.json --json
```

`--format auto` infers the format from the extension. Invalid documents exit
with code `2` and print the reasons.

## Structure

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

- `src/main.rs`: layer protocol, command dispatch and help.
- `src/features/`: one module per feature.
- `xfetch-layer.json`: layer identity and catalog metadata.
- `index.json`: one catalog entry for the `dev` layer.
- `scripts/generate_catalog.py`: generates `index.json` from the manifest.

## Add a feature

1. Add `src/features/<name>/mod.rs`.
2. Register it in `src/features/mod.rs`.
3. Add a dispatch arm and help line in `src/main.rs`.
4. Add it to `describe` in `src/main.rs`.
5. Add it to the README and structure docs.
6. Add tests.
7. Run `bash scripts/ci.sh`.

No new catalog entry is needed: the layer stays `dev`.

## Catalog

`index.json` has one entry:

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

## Local validation

```bash
bash scripts/ci.sh
```

## Local install

```bash
cargo build
xfetch layer install .
xfetch dev git --short
```

The direct path uses the working tree. A catalog install by name uses
`XFETCH_LAYER_REPO` and only sees committed repository content.

## Production dependency

`Cargo.toml` uses the published version:

```toml
xfetch-layer-api = "0.3.3"
```

Local development uses a gitignored `.cargo/config.toml` that patches
crates.io to the sibling API checkout. CI generates the same patch from a
sibling API clone. Once `xfetch-layer-api` 0.3.3 is published, the patch is no
longer required.

## Documentation

- [English structure](docs/en/structure.md)
- [Estructura en español](docs/es/estructura.md)
