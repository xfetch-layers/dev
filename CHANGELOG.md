# Changelog

## [0.1.1] - 2026-12-27

### Added

- `tree --all` (alias `--unlimited`) displays the full tree with hidden
  entries, no default heavy-directory skipping, no default entry/depth limits,
  Unicode connectors and language/file icons; text mode streams entries through
  `dirrs::visit`, while `--json` and `--size` use the complete tree model
  (`--jsonl` also streams unless `--size` is set).
- `tree` limits and traversal options: `--max-files N`, `--max-depth N`,
  `--follow-symlinks` with cycle reporting, and `--no-ignore` to disable the
  default heavy-directory skip list. Explicit limits are honored with `--all`.
- `tree` filters and ordering: `--ext`/`--extension`, `--exclude-ext`,
  `--include`, `--exclude`, `--min-size`, `--max-size`, `--sort
  name|size|modified` (with `mtime` alias) and `--dirs-first`.
- `tree` display options: `--root-label`, `--no-root`, `--size-format
  human|bytes`, `--icons`, and `--glyphs`/`--no-glyphs`/`--ascii`; value flags
  also accept `--option=value`.
- JSON output from `tree` now includes `truncated_by`, and adds `glyph` and
  optional `language` fields when icons are enabled.
- `tree --details` (aliases `-l`, `--info`) shows inline kind, size,
  modified-UTC date and `rw`/`ro` per entry and collects metadata for JSON/JSONL
  without printing the trailing text metadata block unless `--metadata` is also
  given; it does not enable `--size`, and `--all --details` still streams text
  when neither `--json`, `--jsonl` nor `--size` is set.
- `tree --jsonl` (alias `--ndjson`) emits one compact JSON object per line with
  `entry` records followed by a `summary` record, streams through `dirrs::visit`
  unless `--size` requires the full `dirrs::scan` tree, and is mutually
  exclusive with `--json` (usage error, exit `2`).
- Developer commands now traverse and count without hidden file-count, depth or
  byte-budget caps by default: the shared project walker, `project` inventories,
  `review` file scanners, `review lines`, `project languages` and `tree` return
  complete results. Existing `--limit` flags are opt-in caps without clamp;
  `project todo` and `review doc`, `links`, `imports`, `hygiene` and `shell`
  accept `--limit N` to bound their work explicitly.
- `xfetch dev project workspace` now discovers Cargo, Node (npm/pnpm/yarn), Go
  and Python (uv/Poetry) workspaces, reports `ecosystems` and sorted
  multi-ecosystem members with `ecosystem`, and merges duplicate dependency
  versions from member manifests with root `Cargo.lock` duplicates per
  `(ecosystem, name)`.
- `xfetch dev project ports [--json]` lists `EXPOSE` ports from root Dockerfiles
  (`Dockerfile*` / `*.Dockerfile`) and published `ports:` entries from Compose
  service definitions in scan order.
- `xfetch dev review lines` adds `--by-dir`/`--folders` directory aggregation,
  `--summary` totals-only output, and text-only
  `--metric code|code-comments|blank|all` (aliases `code+comments`,
  `code_comments` and `lines`); JSON totals and file/directory entries now
  include `lines` and `code_comments`, and `--by-dir` emits `directories`
  instead of `files`.

### Fixed

- `tools versions` and `tools toolchain` treat tools whose version command
  exits unsuccessfully as not found, avoiding macOS stubs such as
  `/usr/bin/java` from being reported as installed versions.
- Windows: tool lookup now resolves executables through `PATHEXT` (`.exe`,
  `.cmd`, `.bat`), so `tools versions`, `tools path`, `check` and
  `review shell` find installed commands and report `.cmd` shims such as `npm`.
- Windows: `tools versions` and `tools toolchain` fall back from `python3` to
  `python`/`py` when the `python3` alias fails or is only the Store stub.
- Windows: displayed canonical paths strip the verbatim `\\?\` prefix (and
  restore `\\` for UNC paths) in `project detect`, `project doctor`,
  `project readme`, `project license`, `project editorconfig` and `summary`.
- `tree` documentation now describes platform hidden flags exposed through
  `dirrs` (`UF_HIDDEN` on macOS, filesystem hidden attribute on Windows).

### Changed

- All `dev` feature source and test files are split by responsibility so every
  Rust file is at or below 100 lines, including `tree`, `review`, `project`,
  `layer`, `check`, `tools`, `summary` and `util`; CLI and output behavior are
  unchanged.
- Documentation now sets an explicit 100-line module-size convention, splitting
  larger source and test files by responsibility.
- Updated the external `reviewers` dependency to `0.1.3` and `dirrs` to
  `0.1.2` from crates.io.
- Documentation now distinguishes production crates.io dependencies from
  optional local workspace overrides.

## [0.1.0] - 2026-12-18

### Added

- CI workflow now builds `--release` only on pushes to `main`, then creates and
  pushes the `vX.Y.Z` tag and a GitHub Release when the version is new; a new
  `Security` workflow runs `cargo audit` for pull requests to `dev`/`main` and
  pushes to `main`; `scripts/ci.sh` runs `cargo audit` when installed.
- `xfetch dev tree [path] [--limit N] [--hidden|-a] [--dirs-only|-d] [--size] [--metadata] [--stats] [--glyphs|--no-glyphs|--ascii] [--json]`
  displays a recursive directory tree for the project root or a given path with
  Unicode or ASCII connectors, deterministic sorting, hidden and directory-only
  filters, file and recursive directory sizes, portable metadata, aggregate
  stats, traversal errors, bounded entries (default 500, max 1000) and JSON
  output. Scanning, metadata, stats, the owned tree model and text rendering
  are delegated to the new sibling `dirrs` crate; the layer owns CLI parsing,
  path resolution and JSON/text presentation.
- `xfetch dev review hygiene <path> [--max-line N] [--json]` (alias
  `file-hygiene`) checks plain-text hygiene with `reviewers::hygiene`,
  delegating text checks, named per-file reports (`check_file`) and batch
  aggregation (`check_files`) to the library: BOM, CRLF, trailing spaces or
  tabs, missing final newline and long lines (default 120 characters). Single
  files and directories produce text or JSON reports and exit with code `2`
  when issues are found.
- `xfetch dev project env [--json]` compares variable keys across `.env`,
  `.env.example` and `.env.sample` with `reviewers::formats::env::keys`,
  reporting missing/extra keys per file and `in_sync` without ever printing
  values.
- `xfetch dev review imports <path> [--all] [--json]` checks relative imports
  in JavaScript/TypeScript source files (`.js`, `.jsx`, `.mjs`, `.cjs`, `.ts`,
  `.tsx`, `.mts`, `.cts`) using `reviewers::imports`. It reports broken
  relative imports, treats bare packages and URLs as external, resolves
  extensions, `index.*` and TypeScript JavaScript-extension fallbacks, and
  exits with code `2` on broken imports. Text and JSON output support `--all`
  with status `ok`, `external` or `missing`.
- `xfetch dev review lines <path> [--json] [--limit N]` and
  `xfetch dev review lines --all` count code, comment and blank lines per file
  using `reviewers::count`; `<path>` may be a file or a directory, and `--all`
  scans every file under the current directory. Text output prints one block
  per file headed by its file name and extension; JSON adds `files` and totals.
- `post_render` layer hook: when enabled in the `layers` configuration, each
  fetch appends the aggregate `review lines` summary to the rendered output.
  The feature description advertises the `post_render` hook.
- Updated the external `reviewers` dependency to `0.1.2` for line counting and
  the new pure helpers (`semver`, TOC rendering, changelog notes, EditorConfig
  glob matching, file-oriented text hygiene and dotenv key extraction).
- `review lines` accepts `--language <list>` (comma-separated keys, repeatable)
  to restrict counting and `--total` to append aggregate code/comment totals to
  text output.
- `review manifest [path]` validates `Cargo.toml` / `package.json` structure and
  semantic versions.
- `review shell --shellcheck` runs `shellcheck` instead of `<shell> -n`.
- `release notes [version] [--path <file>] [--json]` extracts one changelog
  section; `release check` now also verifies that versions are valid semver.
- `tools path [name...] [--json]` locates executables on `PATH` and reports
  duplicates; `tools versions` covers `bun`, `deno`, `uv`, `rustup`,
  `terraform`, `kubectl`, `helm`, `podman`, `just`, `task` and `shellcheck`.
- `check` detects Go (`gofmt`, `go vet`, `go test`), `just check`, `task check`,
  Gradle, Maven and configured CMake builds.
- `summary --lines` adds aggregate code/comment/blank counts to text and JSON.

## 17-12-2026

### Changed

- `xfetch dev review links` now validates `#anchor` fragments against target
  files whose format defines anchors (Markdown, HTML, SVG, XML, reStructuredText,
  AsciiDoc, Org, TeX and Typst), caching target anchors per file. Targets in
  other formats or unreadable targets are treated as existing without anchor
  verification.
- `review toc`, `review schema check` and `review changelog` now delegate their
  pure text logic to the external `reviewers` crate (`formats::md::headings`,
  `validate_instance` and `changelog::validate`); the layer keeps argument
  parsing, bounded file reads, path resolution and output rendering.
- `review schema check` accepts JSON or YAML schema files, supports boolean
  schemas and applies `additionalProperties: false` even without a `properties`
  map.
- Markdown heading extraction for `review toc` now comes from the library and
  skips YAML front matter and backtick/tilde fenced code blocks consistently
  with `review links`.
- `review doc --line` now consumes structured diagnostics from
  `reviewers::validate_diagnostics`; the layer no longer parses line numbers
  from error strings and the text/JSON diagnostic output is unchanged.
- `project editorconfig` now delegates semantic validation to
  `reviewers::editorconfig::validate`; the layer only resolves the path, reads
  the bounded file and renders the report.
- `review toc --check` now uses `reviewers::formats::links::extract` and
  `split_anchor`, so anchor-like text in front matter, fenced code blocks and
  inline code is no longer reported as a missing anchor.
- `release check` now matches the changelog version against the parsed versions
  from `reviewers::changelog::validate` instead of a raw substring search.
- Updated the external `reviewers` dependency to the published `0.1.1`
  release; the temporary local path patch was removed.

## 16-12-2026

### Added

- `xfetch dev review doc` now accepts a file or a directory. With a directory it
  requires `--format` and validates every matching file with bounded traversal
  (depth, file count and size), skipping `.git`, `target`, `node_modules` and
  `vendor`.
- Markdown health checks in `review doc --format md`: required level-1 heading,
  balanced fenced code blocks, inline code, emphasis markers, front matter,
  ATX heading spacing and control characters.
- `xfetch dev review doc --line` adds source context to validation errors:
  previous, offending and next lines in text output, and a `diagnostics` array
  with `message`, `line`, `source` and `context` in `--json` output.
- Progressive `--help` across features and subcommands: each level shows only
  its own synopsis/options, `--help` wins over unrelated arguments, aliases
  (`project`, `list`) and `=`-value forms are documented, and help text matches
  the implemented flags. `--help` text lives in per-level `help.rs` modules,
  shared `--json` parsing was consolidated in `features/util/args.rs`, default
  command parsing/help moved into `project/detect` and `tools/versions`, and all
  inline tests were moved to sibling `tests.rs` modules.
- Document format validators now come from the external `reviewers` crate
  (`reviewers = "0.1.0"` from crates.io, source at
  `github.com/rscluster/reviewers`), a pure `std` library with no external
  dependencies, no IO, no network access and `#![forbid(unsafe_code)]`, covering
  the document validators plus the Markdown slug helpers. It covers 38 formats,
  one module per format: openapi, asyncapi, jsonschema, json, jsonc, json5,
  jsonl, toml, yaml, md, svg, xml, ini, properties, env, csv, tsv, hcl, kdl,
  graphql, sql, proto, html, rst, adoc, org, tex, typ, text, po, bib, diff, srt,
  vtt, ics, css, dockerfile and ron. `DocFormat::ALL`, `DocFormat::extensions()`
  and `detect_format()` expose the mapping, including special filenames such as
  `Dockerfile`, `openapi.yaml`, `asyncapi.yaml`, `*.schema.json`, `.env`,
  `.editorconfig` and `Cargo.lock`.
- Pure `std` validators were added for API/schema contracts (`openapi`,
  `asyncapi`, `jsonschema`), `svg`, `po`, `bib`, `diff`, `srt`, `vtt`, `ics`,
  `css`, `dockerfile` and `ron`, and the existing format validators were
  rewritten without external crates. Checks now include duplicate-key/ID/label
  detection, internal reference resolution, Markdown heading jumps, table
  consistency and reference/footnote validation, plus semantic checks for API,
  schema and localization/media formats.

### Changed

- Document format validators moved from `src/features/review/` to the external
  `reviewers` crate; `review doc`, `review links` and `review toc` import them
  from `reviewers`. `review doc` now supports all 38 formats.
- `scripts/ci.sh` runs Clippy and tests over the layer crate.

## 15-12-2026

### Added

- `xfetch dev project scripts`: lists script files detected by extension or
  shebang, showing the name and the path below it, with a Nerd Font glyph per
  type by default. An optional `[path]` selects the directory to scan (defaults
  to the current directory). `--no-glyphs` hides the glyph, `--type` filters by
  type and `--limit` caps the number of entries. The command is read-only and
  bounded and never reads the executable bit or file metadata.
- `xfetch dev project languages`: counts files, bytes and lines per language
  (extension or special filename), sorted by size, with a Nerd Font glyph per
  language by default. Accepts an optional `[path]`, `--primary` (only the
  predominant language), `--no-glyphs`, `--limit` and `--json`. Line counting is
  bounded by per-file and total read budgets.
- `xfetch dev project frameworks`: detects frameworks and tooling from manifests
  (`package.json`, `Cargo.toml`, `pyproject.toml`, `composer.json`,
  `requirements.txt`, `go.mod`, `Gemfile`, `pom.xml`, `build.gradle`,
  `pubspec.yaml`, `mix.exs`, `*.csproj`, `Package.swift`) and config filenames.
  Accepts an optional `[path]`, `--primary`, `--kind` (frontend, backend,
  mobile, desktop, ml, ui, build, testing), `--no-glyphs`, `--limit` and
  `--json`.

## 11-12-2026

### Changed

- Moved the git feature out of `dev` into the standalone `git` layer published
  from `xfetch-layers/git`. `xfetch dev git ...` is now `xfetch git ...`.
- `xfetch dev summary` no longer includes git state. Use `xfetch git --short`
  for repository context and `xfetch dev summary` for project and tools.

## 10-12-2026

### Added

- `xfetch dev git` now covers `status`, `branch`, `tags`, `since`, `stash`,
  `changelog`, `commit`, `hooks`, `tracked-ignored`, `large` and `binary`.
- `xfetch dev project` now covers `detect`, `doctor`, `readme`, `license`,
  `editorconfig`, `structure`, `gitignore`, `todo`, `size`, `container`,
  `workspace`, `deps` and `ci`.
- `xfetch dev tools` now covers `versions`, `env` and `toolchain`.
- `xfetch dev review` now covers `doc`, `links`, `shell`, `changelog`, `toc`
  and `schema`.
- New `xfetch dev release` feature with `check` and `semver`.
- New `xfetch dev summary` feature for a one-shot project, git and tool
  overview.
- New `xfetch dev check` feature to detect and run project formatters, linters
  and tests.
- `src/features/util.rs` with bounded command/file helpers, path resolution and
  toolchain pin detection.
- JSON output for every new command.
- Per-feature README files for the new commands.

### Changed

- Bumped the layer version in `Cargo.toml`, `xfetch-layer.json` and
  `index.json`.
- Moved semver validation into the shared utility module.

## 08-12-2026

### Changed

- Reworked the layer internals around a feature registry. `src/main.rs` now
  only calls `features::run()`; `src/features/layer.rs` owns protocol
  handling, dispatch, help and `describe`; each feature implements the shared
  `Feature` trait. Adding a feature now requires a new folder plus one entry
  in `declare_features!` in `src/features/mod.rs`. The XFetch Layers API is
  unchanged.
- Slimmed the root README and moved detailed structure and usage guidance to
  `docs/` and per-feature README files.

## 07-12-2026

### Added

- Single `dev` layer installed as `xfetch-layer-dev`; features are installed
  and versioned together.
- `xfetch dev git`: repo, branch, commit, status and upstream context.
- `xfetch dev project`: markers, languages and package managers.
- `xfetch dev tools`: installed tool versions.
- `xfetch dev review doc`: JSON, JSONC, TOML and Markdown validation with
  `--format auto|json|jsonc|toml|markdown` and JSON reports.
- Feature folders under `src/features/`; format parsers under
  `src/features/review/parser/` (`json`, `jsonc`, `toml`, `markdown`).
- Generated `index.json` catalog with one `dev` entry.
- English and Spanish structure documentation.
- Local validation with `scripts/ci.sh`.
- GitHub Actions workflow for the category repository.

### Security

- Bumped `serde_json` to `1.0.157` to address RUSTSEC-2026-0649 and
  RUSTSEC-2026-0650.
- `cargo audit --deny warnings` is clean.

### Maintenance

- `Cargo.toml` targets `xfetch-layer-api = "0.3.3"`; local and CI builds patch
  crates.io to a sibling API checkout until the crate is published.
- Committed `Cargo.lock` for reproducible builds.
