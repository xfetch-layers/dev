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
├── .github/workflows/
│   ├── ci.yml
│   └── security.yml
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
│   │   │   ├── check.md
│   │   │   └── tree.md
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
│       │   ├── check.md
│       │   └── tree.md
│       └── structure/
│           ├── 01-architecture.md
│           ├── 02-code-layout.md
│           ├── 03-layer-and-release.md
│           ├── 04-development.md
│           └── 05-candidates-and-boundaries.md
└── src/
    ├── features/
    │   ├── check/
    │   │   ├── detect.rs
    │   │   ├── help.rs
    │   │   ├── mod.rs
    │   │   └── render.rs
    │   ├── feature.rs
    │   ├── help.rs
    │   ├── layer/
    │   │   └── tests.rs
    │   ├── layer.rs
    │   ├── mod.rs
    │   ├── project/
    │   │   ├── detect/
    │   │   │   ├── help.rs
    │   │   │   └── mod.rs
    │   │   ├── ecosystem/
    │   │   │   ├── ci/
    │   │   │   │   ├── help.rs
    │   │   │   │   ├── mod.rs
    │   │   │   │   └── tests.rs
    │   │   │   ├── container/
    │   │   │   │   ├── help.rs
    │   │   │   │   ├── mod.rs
    │   │   │   │   └── tests.rs
    │   │   │   ├── deps/
    │   │   │   │   ├── help.rs
    │   │   │   │   └── mod.rs
    │   │   │   ├── mod.rs
    │   │   │   ├── paths.rs
    │   │   │   └── workspace/
    │   │   │       ├── help.rs
    │   │   │       └── mod.rs
    │   │   ├── format/
    │   │   │   └── tests.rs
    │   │   ├── format.rs
    │   │   ├── frameworks/
    │   │   │   ├── catalog/
    │   │   │   │   ├── backend/
    │   │   │   │   │   ├── go.rs
    │   │   │   │   │   ├── jvm.rs
    │   │   │   │   │   ├── mod.rs
    │   │   │   │   │   ├── node.rs
    │   │   │   │   │   ├── other.rs
    │   │   │   │   │   ├── python.rs
    │   │   │   │   │   └── rust.rs
    │   │   │   │   ├── build.rs
    │   │   │   │   ├── desktop.rs
    │   │   │   │   ├── frontend.rs
    │   │   │   │   ├── ml.rs
    │   │   │   │   ├── mobile.rs
    │   │   │   │   ├── mod.rs
    │   │   │   │   ├── testing.rs
    │   │   │   │   ├── tests.rs
    │   │   │   │   └── ui.rs
    │   │   │   ├── help.rs
    │   │   │   ├── manifests/
    │   │   │   │   ├── cargo/
    │   │   │   │   │   └── tests.rs
    │   │   │   │   ├── cargo.rs
    │   │   │   │   ├── go/
    │   │   │   │   │   └── tests.rs
    │   │   │   │   ├── go.rs
    │   │   │   │   ├── json/
    │   │   │   │   │   └── tests.rs
    │   │   │   │   ├── json.rs
    │   │   │   │   ├── mod.rs
    │   │   │   │   ├── python/
    │   │   │   │   │   └── tests.rs
    │   │   │   │   ├── python.rs
    │   │   │   │   ├── ruby/
    │   │   │   │   │   └── tests.rs
    │   │   │   │   └── ruby.rs
    │   │   │   ├── matchers/
    │   │   │   │   └── tests.rs
    │   │   │   ├── matchers.rs
    │   │   │   ├── mod.rs
    │   │   │   ├── options/
    │   │   │   │   └── tests.rs
    │   │   │   ├── options.rs
    │   │   │   ├── render.rs
    │   │   │   ├── scan.rs
    │   │   │   └── tests.rs
    │   │   ├── health/
    │   │   │   ├── doctor/
    │   │   │   │   ├── help.rs
    │   │   │   │   └── mod.rs
    │   │   │   ├── editorconfig/
    │   │   │   │   ├── help.rs
    │   │   │   │   ├── mod.rs
    │   │   │   │   └── tests.rs
    │   │   │   ├── files.rs
    │   │   │   ├── license/
    │   │   │   │   ├── help.rs
    │   │   │   │   ├── mod.rs
    │   │   │   │   └── tests.rs
    │   │   │   ├── mod.rs
    │   │   │   ├── readme/
    │   │   │   │   ├── help.rs
    │   │   │   │   └── mod.rs
    │   │   │   └── structure/
    │   │   │       ├── help.rs
    │   │   │       └── mod.rs
    │   │   ├── help.rs
    │   │   ├── hygiene/
    │   │   │   ├── env/
    │   │   │   │   ├── help.rs
    │   │   │   │   ├── mod.rs
    │   │   │   │   └── tests.rs
    │   │   │   ├── gitignore/
    │   │   │   │   ├── help.rs
    │   │   │   │   └── mod.rs
    │   │   │   ├── mod.rs
    │   │   │   ├── size/
    │   │   │   │   ├── help.rs
    │   │   │   │   └── mod.rs
    │   │   │   └── todo/
    │   │   │       ├── help.rs
    │   │   │       ├── mod.rs
    │   │   │       └── tests.rs
    │   │   ├── languages/
    │   │   │   ├── classify/
    │   │   │   │   └── tests.rs
    │   │   │   ├── classify.rs
    │   │   │   ├── help.rs
    │   │   │   ├── language.rs
    │   │   │   ├── mod.rs
    │   │   │   ├── render/
    │   │   │   │   └── tests.rs
    │   │   │   ├── render.rs
    │   │   │   ├── stats/
    │   │   │   │   └── tests.rs
    │   │   │   ├── stats.rs
    │   │   │   └── tests.rs
    │   │   ├── mod.rs
    │   │   ├── scripts/
    │   │   │   ├── detect/
    │   │   │   │   └── tests.rs
    │   │   │   ├── detect.rs
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   ├── render.rs
    │   │   │   ├── tests.rs
    │   │   │   ├── types/
    │   │   │   │   └── tests.rs
    │   │   │   └── types.rs
    │   │   └── walk.rs
    │   ├── registry.rs
    │   ├── release/
    │   │   ├── check/
    │   │   │   ├── help.rs
    │   │   │   └── mod.rs
    │   │   ├── help.rs
    │   │   ├── mod.rs
    │   │   ├── notes/
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   └── tests.rs
    │   │   ├── semver/
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   └── tests.rs
    │   │   └── versions.rs
    │   ├── review/
    │   │   ├── changelog/
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   └── tests.rs
    │   │   ├── doc/
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   └── tests.rs
    │   │   ├── files.rs
    │   │   ├── help.rs
    │   │   ├── hygiene/
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   └── tests.rs
    │   │   ├── imports/
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   └── tests.rs
    │   │   ├── links/
    │   │   │   ├── files.rs
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   └── tests.rs
    │   │   ├── lines/
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   ├── render.rs
    │   │   │   ├── syntax.rs
    │   │   │   └── tests.rs
    │   │   ├── manifest/
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   └── tests.rs
    │   │   ├── mod.rs
    │   │   ├── schema/
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   └── tests.rs
    │   │   ├── shell/
    │   │   │   ├── help.rs
    │   │   │   └── mod.rs
    │   │   └── toc/
    │   │       ├── help.rs
    │   │       ├── mod.rs
    │   │       └── tests.rs
    │   ├── summary/
    │   │   ├── help.rs
    │   │   └── mod.rs
    │   ├── tools/
    │   │   ├── env/
    │   │   │   ├── help.rs
    │   │   │   └── mod.rs
    │   │   ├── help.rs
    │   │   ├── mod.rs
    │   │   ├── paths/
    │   │   │   ├── help.rs
    │   │   │   ├── mod.rs
    │   │   │   └── tests.rs
    │   │   ├── toolchain/
    │   │   │   ├── help.rs
    │   │   │   └── mod.rs
    │   │   └── versions/
    │   │       ├── help.rs
    │   │       └── mod.rs
    │   ├── tree/
    │   │   ├── json/
    │   │   │   ├── jsonl.rs
    │   │   │   ├── jsonl_entries.rs
    │   │   │   ├── mod.rs
    │   │   │   └── shared.rs
    │   │   ├── options/
    │   │   │   ├── display_options.rs
    │   │   │   ├── filters.rs
    │   │   │   ├── flags.rs
    │   │   │   ├── mod.rs
    │   │   │   ├── parse.rs
    │   │   │   ├── traversal.rs
    │   │   │   └── values.rs
    │   │   ├── tests/
    │   │   │   ├── all.rs
    │   │   │   ├── details.rs
    │   │   │   ├── filters.rs
    │   │   │   ├── fixtures.rs
    │   │   │   ├── jsonl.rs
    │   │   │   ├── limits.rs
    │   │   │   ├── metadata.rs
    │   │   │   ├── streaming.rs
    │   │   │   ├── symlinks.rs
    │   │   │   └── text.rs
    │   │   ├── text/
    │   │   │   ├── custom.rs
    │   │   │   ├── mod.rs
    │   │   │   └── stream.rs
    │   │   ├── display.rs
    │   │   ├── help.rs
    │   │   ├── mod.rs
    │   │   ├── scan.rs
    │   │   ├── summary.rs
    │   │   ├── tests.rs
    │   │   └── time.rs
    │   └── util/
    │       ├── args.rs
    │       ├── fs.rs
    │       ├── mod.rs
    │       ├── process.rs
    │       ├── semver/
    │       │   └── tests.rs
    │       ├── semver.rs
    │       └── toolchain.rs
    └── main.rs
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
  `pre_fetch` and `post_render` (which appends the `review lines` summary),
  dispatches features, owns the top-level help and writes one `LayerResponse`.
- `registry.rs` resolves a feature by name.

Each feature is a folder with its own module tree and `help.rs`; when a
module has tests, they live in a sibling `tests.rs`, and larger suites split
cases under a sibling `tests/` directory (for example `tree/tests/`,
`review/doc/tests/`, `review/lines/tests/`, `review/links/tests/` and
`layer/tests/`). A feature `mod.rs` owns
the `Feature` implementation, command dispatch and feature-level help; each
command module keeps its own argument parsing, text output, command `help.rs`
and optional sibling `tests.rs`; shared helpers follow the
module-per-responsibility convention described in
[Architecture](01-architecture.md). Feature documentation is not stored under
`src/`; it lives in `docs/en/features/<feature>.md` and
`docs/es/features/<feature>.md` with the full morphology of every command.

Help is progressive: `features/help.rs` renders the top-level feature list,
`<feature>/help.rs` renders the feature commands and `<command>/help.rs`
renders only that command synopsis and options. `layer.rs` and feature
`mod.rs` files dispatch to the matching help module.

Examples of the split:

- `project/health/`, `project/hygiene/` and `project/ecosystem/` group commands
  by concern; every command has its own folder (`doctor/`, `size/`, `workspace/`,
  ...) and group helpers (`files`, `paths`) stay at the group root; shared
  `--json`/help flag parsing comes from `util::parse_json_args` and
  `util::is_help`.
  `walk.rs` and `format.rs` live at `project/` because several subfeatures share
  them.
- `project/scripts/`, `project/languages/` and `project/frameworks/` live
  directly under `project/` because they are project inventories, and give each
  subfeature a folder named after its command with support modules inside
  (`types`, `classify`, `detect`, `render`, `options`, `catalog`, `manifests`,
  `scan`, ...).
- `release/` splits the feature shell, `check/`, `semver/`, `notes/` and the
  version reader helpers (`versions`).
- `review/` gives every subcommand its own folder (`doc/`, `links/`,
  `hygiene/`, `imports/`, `lines/`, `manifest/`, `shell/`, `changelog/`,
  `toc/`, `schema/`, `all/`) with argument parsing, file reads with documented
  per-file caps, path resolution and rendering; `files.rs` is the feature's
  text-file collector (4 MiB per-file cap; uncapped directory walk). `imports/`
  checks relative JavaScript/TypeScript imports; `lines/`
  accepts a file, a directory or `--all`, filters by `--language`, aggregates by
  directory (`--by-dir`), emits summary totals (`--summary`) and selects the
  text metric (`--metric`). `manifest/` validates `Cargo.toml` / `package.json`;
  `shell/` supports `--shellcheck`. Pure text checks come from the external
  `reviewers` crate: format validators, generic code/comment line counting and
  syntax presets, link extraction and anchors, import extraction/resolution,
  Markdown TOC rendering, JSON Schema instance validation, changelog
  validation/notes, EditorConfig glob matching, semver, file hygiene and
  dotenv key extraction.
- `tools/` gives `versions`, `env`, `paths` and `toolchain` their own folders and
  shares flag parsing through `util::parse_json_args`; `paths/` resolves
  executables on PATH and flags duplicates. `check/` splits detection
  (`detect.rs`) from rendering (`render.rs`); `summary/` optionally includes
  aggregate line counts with `--lines`.
- `tree/` owns CLI parsing (`options/`), help, filter/sort option mapping
  (`scan.rs`), text presentation (`text/` for base, custom and streaming), JSON
  and JSONL rendering (`json/`), inline details/icons (`display.rs`, `time.rs`)
  and summary/metadata/error blocks (`summary.rs`) for `xfetch dev tree`;
  directory scanning, streaming visits, metadata, stats, the tree model and base
  text rendering are delegated to the external `dirrs` crate (`scan`, `visit`,
  `render_text_with`, `format_size`). Tests live under `tests/` split by concern
  and declared from the sibling `tests.rs`. `reviewers` remains a pure in-memory
  library with no filesystem access and is unchanged; filesystem metadata and
  scanning stay in `dirrs`.

Current features:

| Module | Command | Purpose | Reference |
| --- | --- | --- | --- |
| `project/` | `xfetch dev project` | Detection, health checks, hygiene and ecosystem facts | [project](../features/project.md) |
| `tools/` | `xfetch dev tools` | Tool versions, PATH lookup, environment and toolchain pins | [tools](../features/tools.md) |
| `review/` | `xfetch dev review` | Documents, links, hygiene, imports, code lines, manifests, shell, changelogs, TOC and schemas | [review](../features/review.md) |
| `release/` | `xfetch dev release` | Release preflight, version checks and changelog notes | [release](../features/release.md) |
| `summary/` | `xfetch dev summary` | Project, tool and optional line-count overview | [summary](../features/summary.md) |
| `check/` | `xfetch dev check` | Detect and run formatters, linters and tests | [check](../features/check.md) |
| `tree/` | `xfetch dev tree` | Directory tree with Unicode/ASCII connectors, filters, sizes, details, icons and JSON/JSONL | [tree](../features/tree.md) |

## The `review` feature

The review feature groups document checks:

```text
xfetch dev review doc <path> [--all] [--format auto|<format>] [--limit N] [--line]
xfetch dev review links <path> [--all] [--limit N]
xfetch dev review hygiene <path> [--max-line N] [--limit N]
xfetch dev review imports <path> [--all] [--limit N]
xfetch dev review lines <path> [--language <list>] [--by-dir|--folders] [--summary] [--metric code|code-comments|blank|all] [--total] [--limit N]
xfetch dev review manifest [path]
xfetch dev review all <path> [--line]
xfetch dev review shell <path>... [--shell bash|sh|zsh] [--shellcheck] [--limit N]
xfetch dev review changelog [path]
xfetch dev review toc <path> [--check]
xfetch dev review schema check <doc> --schema <file>
```

Every command accepts `--json` and exits with code `2` on validation errors.

Formats (`DocFormat::ALL` from the `reviewers` crate):

- `auto`: infer from the filename or extension, including special files such
  as `Dockerfile`, `openapi.yaml`, `asyncapi.yaml`, `*.schema.json`, `.env`,
  `.editorconfig` and `Cargo.lock`;
- `openapi`, `asyncapi`, `jsonschema`: API and schema contracts, parsing JSON
  or YAML and resolving internal `$ref` pointers;
- `json`, `jsonc`, `json5`, `jsonl`: JSON family;
- `toml`, `yaml`, `ini`, `properties`, `env`, `csv`, `tsv`, `hcl`, `kdl`, `ron`:
  configuration and data formats;
- `xml`, `svg`, `html`, `css`: markup and web formats;
- `md`, `rst`, `adoc`, `org`, `tex`, `typ`, `text`: documents and Markdown
  health checks (heading structure, tables, references/footnotes, code fences,
  emphasis and control characters);
- `graphql`, `sql`, `proto`: query and schema languages;
- `po`, `bib`, `diff`, `srt`, `vtt`, `ics`, `dockerfile`: localization, build,
  patch and media formats.

A directory input with an explicit format validates every matching file. See
[review feature](../features/review.md) for the complete check matrix.

Invalid documents exit with code `2`. The JSON report is:

```json
{
  "path": "README.md",
  "format": "md",
  "valid": false,
  "errors": ["line 2: unclosed fenced code block"]
}
```

The Markdown check is a structural health check, not a full CommonMark lint.
