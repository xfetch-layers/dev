# Code layout

[Structure index](../structure.md) · [Español](../../es/structure/02-code-layout.md)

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
│   ├── en/
│   │   ├── 01-overview.md
│   │   ├── 02-usage.md
│   │   ├── 03-feature-contracts.md
│   │   ├── 04-development.md
│   │   ├── 05-testing.md
│   │   ├── 06-release.md
│   │   ├── 07-troubleshooting.md
│   │   ├── structure.md
│   │   ├── features/
│   │   │   ├── project.md
│   │   │   ├── tools.md
│   │   │   ├── review.md
│   │   │   ├── release.md
│   │   │   ├── summary.md
│   │   │   └── check.md
│   │   └── structure/
│   │       ├── 01-architecture.md
│   │       ├── 02-code-layout.md
│   │       ├── 03-layer-and-release.md
│   │       ├── 04-development.md
│   │       └── 05-candidates-and-boundaries.md
│   └── es/
│       ├── 01-vision-general.md
│       ├── 02-uso.md
│       ├── 03-contratos-de-features.md
│       ├── 04-desarrollo.md
│       ├── 05-pruebas.md
│       ├── 06-publicacion.md
│       ├── 07-solucion-de-problemas.md
│       ├── estructura.md
│       ├── features/
│       │   ├── project.md
│       │   ├── tools.md
│       │   ├── review.md
│       │   ├── release.md
│       │   ├── summary.md
│       │   └── check.md
│       └── structure/
│           ├── 01-architecture.md
│           ├── 02-code-layout.md
│           ├── 03-layer-and-release.md
│           ├── 04-development.md
│           └── 05-candidates-and-boundaries.md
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
described in [Architecture](01-architecture.md). Feature documentation is not
stored under `src/`; it lives in `docs/en/features/<feature>.md` and
`docs/es/features/<feature>.md` with the full morphology of every command.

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
