# Dev layer usage

This page lists every command, option and output mode exposed by the `dev`
layer. The layer is invoked through xfetch:

```bash
xfetch dev <feature> [command] [options]
```

For the complete morphology of every subcommand (arguments, options, defaults,
output and JSON contracts), see the per-feature references:
[project](features/project.md), [tools](features/tools.md),
[review](features/review.md), [release](features/release.md),
[summary](features/summary.md), [check](features/check.md),
[tree](features/tree.md).

## Conventions

- `xfetch dev --help` prints the feature list; `xfetch dev <feature> --help`
  prints that feature's help; `xfetch dev <feature> <command> --help` prints the
  command help.
- Every feature accepts `--json` where a structured result is useful.
- Paths are resolved against the layer request working directory (the directory
  where xfetch was invoked).
- Human-readable output goes to stdout; diagnostics go to stderr.
- The layer is read-only and offline. It never installs tools, writes files or
  prints secrets (including values from `.env`).
- Exit code `0` means success; `2` means invalid input or a validation failure.
  A failing `xfetch dev check --run` also exits `2`.

## Command index

```text
xfetch dev project [detect] [--json]
xfetch dev project doctor [--json]
xfetch dev project readme [--json]
xfetch dev project license [--json]
xfetch dev project editorconfig [--json]
xfetch dev project structure [--json]
xfetch dev project gitignore [--json]
xfetch dev project env [--json]
xfetch dev project todo [--limit N] [--json]
xfetch dev project scripts [path] [--json] [--type <list>] [--limit N] [--glyphs|--no-glyphs]
xfetch dev project languages [path] [--primary] [--json] [--limit N] [--glyphs|--no-glyphs]
xfetch dev project frameworks [path] [--primary] [--kind <list>] [--limit N] [--glyphs|--no-glyphs] [--json]
xfetch dev project size [--limit N] [--json]
xfetch dev project container [--json]
xfetch dev project ports [--json]
xfetch dev project workspace [--json]
xfetch dev project deps [--json]
xfetch dev project ci [--json]

xfetch dev tools [versions|list] [--json]
xfetch dev tools env [--json]
xfetch dev tools path [name...] [--json]
xfetch dev tools paths [name...] [--json]
xfetch dev tools toolchain [--json]

xfetch dev review doc <path> [--all] [--format auto|<format>] [--limit N] [--json] [--line]
xfetch dev review links <path> [--all] [--limit N] [--json]
xfetch dev review hygiene <path> [--max-line N] [--limit N] [--json]
xfetch dev review file-hygiene <path> [--max-line N] [--limit N] [--json]
xfetch dev review imports <path> [--all] [--limit N] [--json]
xfetch dev review lines <path> [--language <list>] [--by-dir|--folders] [--summary] [--metric code|code-comments|blank|all] [--total] [--json] [--limit N]
xfetch dev review lines --all [--language <list>] [--by-dir|--folders] [--summary] [--metric code|code-comments|blank|all] [--total] [--json] [--limit N]
xfetch dev review manifest [path] [--json]
xfetch dev review all <path> [--json] [--line]
xfetch dev review shell <path>... [--shell bash|sh|zsh] [--shellcheck] [--limit N] [--json]
xfetch dev review changelog [path] [--json]
xfetch dev review toc <path> [--check] [--json]
xfetch dev review schema check <doc> --schema <file> [--json]

xfetch dev release [check] [--json]
xfetch dev release semver [version] [--json]
xfetch dev release notes [version] [--path <file>] [--json]

xfetch dev summary [--lines] [--json]

xfetch dev check [--list|--run] [--json]

xfetch dev tree [path] [--all] [--limit N] [--max-files N] [--max-depth N] [--hidden] [--dirs-only] [--no-ignore] [--size] [--metadata] [--stats] [--details] [--ext LIST] [--exclude-ext LIST] [--include GLOB] [--exclude GLOB] [--min-size SIZE] [--max-size SIZE] [--sort name|size|modified] [--dirs-first] [--follow-symlinks] [--root-label LABEL] [--no-root] [--size-format human|bytes] [--icons] [--glyphs|--no-glyphs|--ascii] [--json|--jsonl]
```

## project

Detection, health checks and hygiene for the current project.

### `project` / `project detect`

```bash
xfetch dev project
xfetch dev project detect --json
```

Reports marker files, detected languages and package managers.

### `project doctor`

```bash
xfetch dev project doctor
xfetch dev project doctor --json
```

Aggregates the health checks into one report.

### `project readme`

Checks the README structure: title, install, usage, license, contributing,
tests and badges.

```bash
xfetch dev project readme --json
```

### `project license`

Detects the license file and compares it with manifest metadata.

```bash
xfetch dev project license --json
```

### `project editorconfig`

Validates `.editorconfig` structure and values.

```bash
xfetch dev project editorconfig --json
```

### `project structure`

Checks the expected files for the detected project type.

```bash
xfetch dev project structure --json
```

### `project gitignore`

Suggests `.gitignore` patterns for the detected project type.

```bash
xfetch dev project gitignore --json
```

### `project env`

```bash
xfetch dev project env
xfetch dev project env --json
```

Compares keys across `.env`, `.env.example` and `.env.sample` in the project
root (values are never printed). It uses `.env.example` as the template when
present, then `.env.sample`, then `.env`, and reports per-file missing and
extra keys plus `in_sync`. With no env files it returns a note and exits `0`.

### `project todo`

Scans TODO/FIXME/HACK/XXX markers. `--limit <N>` caps collected markers
(default: all) across the uncapped project walk.

```bash
xfetch dev project todo --json
```

### `project size`

Lists the largest files and directories.

```bash
xfetch dev project size
xfetch dev project size --limit 30 --json
```

`--limit <N>` caps both lists (default: all) with no maximum clamp.

### `project container`

Detects Dockerfile, Compose, devcontainer and `.dockerignore` configuration.

```bash
xfetch dev project container --json
```

### `project ports`

Lists ports exposed by root Dockerfiles (`Dockerfile*` / `*.Dockerfile`) and
published by Compose service `ports:` (short string entries and long-form
`target:` values) in scan order.

```bash
xfetch dev project ports
xfetch dev project ports --json
```

### `project workspace`

Discovers workspace members and duplicate dependency versions across Cargo,
Node (npm/pnpm/yarn), Go and Python (uv/Poetry) workspaces. JSON adds
`ecosystems` and a per-member `ecosystem`, and merges root `Cargo.lock`
duplicates with cross-member dependency versions per `(ecosystem, name)`.

```bash
xfetch dev project workspace
xfetch dev project workspace --json
```

### `project deps`

Summarises lockfiles.

```bash
xfetch dev project deps --json
```

### `project ci`

Detects CI configuration and GitHub workflow triggers.

```bash
xfetch dev project ci --json
```

### `project scripts`

Lists script files detected by extension or shebang, showing the name and the
path below it. A Nerd Font glyph is shown per type by default; use
`--no-glyphs` to hide it. `--type` filters by type (for example `sh,ps1`) and
`--limit` caps the number of listed scripts (default: all). The optional
`[path]` selects the directory to scan; it defaults to the project root (the
layer request working directory).

```bash
xfetch dev project scripts
xfetch dev project scripts site --type sh,ps1 --no-glyphs
xfetch dev project scripts --json
```

### `project languages`

Counts files, bytes and lines per language (detected by extension or special
filename). Languages are sorted by size; a Nerd Font glyph is shown per language
by default, hidden with `--no-glyphs`. `--limit` caps the list (default: all),
`--primary` shows only the predominant language and the optional `[path]`
selects the directory to scan (defaults to the project root). Lines are counted
for every recognized non-binary file regardless of size.

```bash
xfetch dev project languages
xfetch dev project languages site --no-glyphs
xfetch dev project languages --primary
xfetch dev project languages --json
```

### `project frameworks`

Detects frameworks and tooling from manifests (`package.json`, `Cargo.toml`,
`pyproject.toml`, `composer.json`, `requirements.txt`, `go.mod`, `Gemfile`,
`pom.xml`, `build.gradle`, `pubspec.yaml`, `mix.exs`, `*.csproj`,
`Package.swift`) and config filenames (`vite.config.*`, `next.config.*`,
`manage.py`, `tauri.conf.json`, ...). Frameworks are grouped by kind, with a
Nerd Font glyph per kind by default, hidden with `--no-glyphs`. `--kind` filters
by kind (frontend, backend, mobile, desktop, ml, ui, build, testing),
`--primary` shows only the top framework, `--limit` caps the list (default:
all), `--json` prints the data and the optional `[path]` selects the directory
to scan (defaults to the project root).

```bash
xfetch dev project frameworks
xfetch dev project frameworks --kind backend,testing --no-glyphs
xfetch dev project frameworks --primary
xfetch dev project frameworks --json
```

## tools

Installed tool versions, environment facts and toolchain pin checks.

### `tools` / `tools versions`

```bash
xfetch dev tools
xfetch dev tools versions --json
```

Reports Rust, Cargo, Git, Node.js, npm, pnpm, Yarn, Python, pip, Go, Java,
Docker, Make and CMake. Missing tools render `null` in JSON.

`list` is an alias of `versions`.

### `tools env`

```bash
xfetch dev tools env
xfetch dev tools env --json
```

Reports OS, shell, terminal, CI, locale and PATH facts without printing
secret-looking variables.

### `tools path`

```bash
xfetch dev tools path
xfetch dev tools paths cargo node --json
```

Locates the given tools (default: every tool checked by `tools versions`) in
`PATH` entries and reports duplicate installations. `paths` is an alias of
`path`. JSON returns `tools` entries with `name`, `paths` and `duplicate`, plus
a `duplicates` count.

### `tools toolchain`

```bash
xfetch dev tools toolchain
xfetch dev tools toolchain --json
```

Compares pins in `rust-toolchain.toml`, `rust-toolchain`, `.nvmrc`,
`.python-version`, `go.mod` and similar files with the installed tools.

## review

Validate documents, links, shell scripts, changelogs and JSON schemas.

### `review doc`

```bash
xfetch dev review doc README.md
xfetch dev review doc Cargo.toml --format toml
xfetch dev review doc config.jsonc --format jsonc
xfetch dev review doc package.json --json
xfetch dev review doc docs/ --format md
xfetch dev review doc docs/ --all
xfetch dev review doc config.yaml --format yaml
xfetch dev review doc README.md --line
```

`--format` accepts `auto` or any supported format: `openapi`, `asyncapi`,
`jsonschema`, `json`, `jsonc`, `json5`, `jsonl`, `toml`, `yaml`, `md`, `svg`,
`xml`, `ini`, `properties`, `env`, `csv`, `tsv`, `hcl`, `kdl`, `graphql`, `sql`,
`proto`, `html`, `rst`, `adoc`, `org`, `tex`, `typ`, `text`, `po`, `bib`,
`diff`, `srt`, `vtt`, `ics`, `css`, `dockerfile` and `ron` (38 formats);
`auto` infers from the filename or extension, including `Dockerfile`,
`openapi.yaml`, `asyncapi.yaml`, `*.schema.json`, `.env`, `.editorconfig` and
`Cargo.lock`. A directory requires `--all` or an explicit format; `--all`
infers each file's format and prefixes every result with the document path.
`--limit` caps documents validated in directory mode (default: all); a single
file is always validated. `--line` adds the offending source line with the
previous and next lines, or a `diagnostics` array with `--json`. The pure
`reviewers` crate provides all validators without external dependencies; see
[review](features/review.md) for the complete check matrix.

### `review links`

```bash
xfetch dev review links README.md
xfetch dev review links docs/ --json
xfetch dev review links docs/ --all
```

Resolves relative links and `#anchors` (same-file and in target files whose
format defines anchors) in Markdown, HTML, CSS, SVG, XML, reStructuredText,
AsciiDoc, Org, TeX, Typst, BibTeX, Protocol Buffers, JSON/YAML structured
documents and iCalendar. External URLs are ignored. `--all` prints every link
with its status and prefixes each line with the document path; `--limit` caps
the files checked (default: all).

### `review hygiene`

```bash
xfetch dev review hygiene src/
xfetch dev review hygiene src/lib.rs --max-line 100 --json
xfetch dev review file-hygiene docs/
```

Checks plain-text hygiene with `reviewers::hygiene`: leading UTF-8 BOM, CRLF
line endings, trailing spaces or tabs, missing final newline and lines longer
than `--max-line` (default 120 characters). `file-hygiene` is an alias. Binary
or non-UTF-8 files are skipped in directory traversal; an unreadable explicit
file is an error. `--limit` caps files checked in directory mode (default:
all). Exits with `2` when issues are found.

### `review imports`

```bash
xfetch dev review imports src/
xfetch dev review imports src/index.ts --json
xfetch dev review imports src/ --all
```

Checks relative imports in JavaScript and TypeScript source files using
`reviewers::imports`. Bare packages, URLs and path aliases are reported as
external; relative and absolute specifiers are resolved with source extensions,
`index.*` fallbacks and TypeScript replacements for JavaScript extensions.
Broken imports exit with code `2`. `--all` lists every import with its status
and `--limit` caps the files checked (default: all); see
[review imports](features/review.md#review-imports).

### `review lines`

Counts code, comment and blank lines per file or per directory. Pass a file or
a directory, or `--all` to scan every file under the current directory; text
output prints one block per file headed by its file name and extension
(relative path for directory scans). All readable UTF-8 non-binary files are
counted regardless of size, and directory walks have no file-count or depth
cap. `--by-dir` (alias `--folders`) aggregates counts by immediate directory
with `files: N` per directory; `--summary` prints only aggregate totals in text
and omits the file/directory arrays in JSON. `--limit` caps the listed file or
directory blocks (default: all) while totals cover every counted file, and
`--json` emits totals plus a `files` or `directories` array, with `lines` and
`code_comments` on totals and entries. `--language` restricts counting to
comma-separated language keys (repeatable); `--metric` selects the text metric
(`code`, `code-comments`, `blank` or `all`); the default text keeps `code:` and
`comments:` lines; `--total` appends aggregate totals using the selected metric.
See [review lines](features/review.md#review-lines).

```bash
xfetch dev review lines src/main.rs
xfetch dev review lines src --by-dir
xfetch dev review lines src --metric code-comments
xfetch dev review lines --all --summary
xfetch dev review lines --all --json
```

`dev` also advertises the `post_render` hook. Enable it in the `layers` list to
append the aggregate `code: N` / `comments: N` summary to every fetch:

```json
"layers": [
    { "layer": "dev", "hooks": ["post_render"] }
]
```

### `review manifest`

```bash
xfetch dev review manifest
xfetch dev review manifest Cargo.toml --json
xfetch dev review manifest package.json
```

Validates `Cargo.toml` and `package.json` structure and checks that declared
versions are valid semver. Without a path it checks both files in the project
root.

### `review all`

```bash
xfetch dev review all docs/
xfetch dev review --all docs/ --json
```

Runs document validation and link checking over the same path, prefixing every
text result with the document path.

### `review shell`

```bash
xfetch dev review shell scripts/ci.sh
xfetch dev review shell scripts/*.sh --shell bash
xfetch dev review shell script.zsh --shell zsh --json
```

`--shell` accepts `bash` (default), `sh` or `zsh`. The interpreter runs with
`-n`; nothing is executed. `--shellcheck` runs `shellcheck` instead, when it is
available on `PATH`. `--limit` caps the scripts checked (default: all).

### `review changelog`

```bash
xfetch dev review changelog
xfetch dev review changelog CHANGELOG.md --json
```

Checks the Keep a Changelog shape: title, `Unreleased`/version sections, dates
and recognised change groups. The default path is `CHANGELOG.md`.

### `review toc`

```bash
xfetch dev review toc README.md
xfetch dev review toc README.md --check
xfetch dev review toc README.md --check --json
```

Prints a table of contents, or verifies that `#anchor` links resolve to
headings with `--check`.

### `review schema check`

```bash
xfetch dev review schema check manifest.json --schema schema.json
xfetch dev review schema check manifest.json --schema schema.json --json
```

Validates JSON against the supported JSON Schema subset: `type`, `required`,
`properties`, `additionalProperties`, `items`, `enum`, `const`, `minLength`,
`maxLength`, `minimum`, `maximum` and boolean schemas. The schema file may be
JSON or YAML; the document must be strict JSON.

## release

Release preflight and version consistency.

### `release` / `release check`

```bash
xfetch dev release
xfetch dev release check --json
```

Compares versions in `Cargo.toml`, `xfetch-layer.json`, `index.json` and
`CHANGELOG.md`. Mismatches, invalid semver values and missing manifests fail; a missing
changelog entry is reported as a warning. The `semver` check requires every
present version to be valid SemVer 2.0.0 (optional leading `v`). Git cleanliness and release tag checks live in the
`git` layer (`xfetch git release <version>`).

### `release semver`

```bash
xfetch dev release semver
xfetch dev release semver 0.1.1
xfetch dev release semver v1.2.3-rc.1+build
xfetch dev release semver 0.1.1 --json
```

Without an argument it validates every version found in the manifests. Invalid
versions exit with code `2`.

### `release notes`

```bash
xfetch dev release notes 0.1.1
xfetch dev release notes --path CHANGELOG.md --json
```

Extracts the changelog section for a version (default: project version) using
`reviewers::changelog::notes`. A missing section exits with code `2`.

## summary

```bash
xfetch dev summary
xfetch dev summary --lines
xfetch dev summary --json
```

Combines project detection with the versions of `rustc`, `cargo`, `node`,
`python3`, `go` and `docker` in one object. `--json` returns `project` and
`tools`. `--lines` also scans the project and adds `code`, `comments` and
`blank` totals to text and JSON output.

Git state is not part of this summary. Use the separate `git` layer:

```bash
xfetch layer install git --repo https://github.com/xfetch-layers/git.git
xfetch git --short
```

## check

```bash
xfetch dev check
xfetch dev check --list
xfetch dev check --json
xfetch dev check --run
```

By default it only reports which commands were detected and whether their
program is installed. `--run` executes every available command and exits `2`
if any of them fails. `--list` is the default report-only mode.

Detection matrix:

| Project | Commands |
| --- | --- |
| Rust (`Cargo.toml`) | `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` |
| Node (`package.json`) | `lint`, `typecheck`, `test`, `build` via the lockfile manager |
| Python (`pyproject.toml`) | `ruff check`, `pytest` when configured |
| Make (`Makefile`) | `make check` when a `check` target exists |

Only detected commands are run; nothing is installed. Output is bounded.

## tree

```bash
xfetch dev tree
xfetch dev tree src
xfetch dev tree . --limit 200 --size --metadata --stats --json
xfetch dev tree docs --hidden --dirs-only --ascii
xfetch dev tree --all --json
xfetch dev tree src --details
xfetch dev tree --all --jsonl
xfetch dev tree . --size --jsonl
xfetch dev tree --ext rs,md --exclude target --sort size --dirs-first
xfetch dev tree --max-depth 2 --follow-symlinks --no-ignore
```

Draws the directory tree for the current project or the given path using the
external `dirrs` crate. Traversal is unlimited by default (no file-count or
depth cap). `--limit` caps listed entries, `--max-files` caps regular/followed
files and `--max-depth` sets the entry depth limit (top-level entries are depth
1); all three are explicit opt-in caps.

`--all`/`--unlimited` includes hidden entries, disables the default
heavy-directory skip list, enables Unicode connectors and Nerd Font icons
(folder, link, language and generic file glyphs), and streams text entries
through `dirrs::visit` unless `--json`, `--jsonl` or `--size` is used;
`--details` still works in that streaming path. Explicit `--limit`, `--max-files`
and `--max-depth` are honored; `--json` and `--size` use the full tree model,
while `--jsonl` streams unless `--size` is set.

`--hidden`/`-a` includes hidden entries and `--dirs-only`/`-d` lists directories
only. `--no-ignore` disables the heavy project directory skips (`.git`,
`target`, `node_modules`, ...); they are skipped by default. Symlinks are shown
as `name -> target` without being followed unless `--follow-symlinks` is given,
which classifies links by target and reports cycles in `errors`. Filters
accept case-insensitive `--ext`/`--extension` and `--exclude-ext` lists,
`*`/`?` name globs with `--include` (non-directories only) and `--exclude`
(which prunes matching directories), and inclusive `--min-size`/`--max-size`
bounds with byte or K/M/G/T binary suffixes. `--sort` selects `name` (default),
`size` (descending; directories use platform metadata before recursive totals)
or `modified` (newest first), and `--dirs-first` groups directories first.

`--size` adds file and recursive directory sizes (`--size-format human|bytes`
controls text; JSON always uses raw bytes), `--metadata` returns portable
metadata, `--stats` adds file/directory/symlink/byte totals, `--root-label` and
`--no-root` control the text root line, and `--icons` adds icons/JSON glyph and
language fields (disabled by `--no-glyphs`/`--ascii`). `--details` (`-l`,
`--info`) appends `(kind, size, modified-UTC, rw|ro)` after any symlink target
in text output and collects metadata objects for JSON/JSONL, but does not print
the trailing metadata block unless `--metadata` is also given and does not
enable recursive sizes; with `--size` the inline size uses recursive directory
totals, otherwise platform metadata lengths. Trailing blocks are shown in the
order `truncated` marker, `stats`, `metadata`, `errors`. JSON includes
`truncated_by` (`"entries"`, `"files"`, `"depth"` or `null`). `--jsonl`
(`--ndjson`) prints one compact JSON object per line (an `entry` record per
entry plus a final `summary` record) and is mutually exclusive with `--json`
(exit `2`); it streams through `dirrs::visit` unless `--size` requires the full
`dirrs::scan` tree, and shares filtering, limits, sorting, symlink handling,
errors and exit codes with the normal tree path. JSON/JSONL report raw bytes
and structured values; `--root-label`, `--no-root` and `--size-format` affect
text only. Non-fatal traversal errors are exposed in `errors`; validation
errors, two paths, invalid values, `--min-size` greater than `--max-size` and
missing/non-directory/unreadable roots exit `2`. Value options accept
`--flag value` or `--flag=value`.

See [tree](features/tree.md) for the complete option and JSON/JSONL contracts.

## JSON output

Structured commands print one JSON object with stable keys and no progress
output on stdout. Diagnostics go to stderr, so output can be piped directly to
`jq`. Example validation report:

```json
{
  "path": "README.md",
  "format": "md",
  "valid": false,
  "errors": ["line 2: unclosed fenced code block"]
}
```

`tools` JSON output is keyed by tool name; missing tools use `null`. `summary`
returns an object with `project` and `tools`.

## Related documents

- [Overview](01-overview.md)
- [Feature contracts](03-feature-contracts.md)
- [Layer structure](structure.md)
- [Troubleshooting](07-troubleshooting.md)
- Feature references: [project](features/project.md), [tools](features/tools.md), [review](features/review.md), [release](features/release.md), [summary](features/summary.md), [check](features/check.md), [tree](features/tree.md)
