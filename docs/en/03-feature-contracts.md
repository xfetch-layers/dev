# Dev feature contracts

The `dev` layer is one feature-first crate with seven vertical slices under
`src/features/`. Every feature implements the internal `Feature` trait
(`name`, `summary`, `run`, `describe`) and exposes a `static FEATURE`; the
layer runner in `layer.rs` handles the protocol and delegates.

This page defines what each feature promises. The detailed command syntax and
complete command morphology are in [Usage](02-usage.md) and the per-feature
references under [features/](features/) ([project](features/project.md),
[tools](features/tools.md), [review](features/review.md),
[release](features/release.md), [summary](features/summary.md),
[check](features/check.md), [tree](features/tree.md)); the module layout is in
[Layer structure](structure.md).

## Common contract

Every feature:

- accepts `-h`/`--help` and prints its own help;
- accepts `--json` where it produces structured data;
- prints results to stdout and diagnostics to stderr;
- resolves relative paths against the layer request working directory;
- returns exit code `2` for invalid input or validation failures;
- performs read-only filesystem access, caps subprocess output and documents any
  per-file or output limits;
- does not write project files, install tools, use the network or print
  secrets (including values from `.env` files).

## `project`

**Purpose:** report facts about the current project without modifying it.

**Commands:** `detect` (default), `doctor`, `readme`, `license`,
`editorconfig`, `structure`, `gitignore`, `env`, `todo`, `scripts`,
`languages`, `frameworks`, `size`, `container`, `ports`, `workspace`, `deps`,
`ci`.

**Inputs:** the project directory (layer request `cwd`), plus `--limit` for
`scripts`, `languages`, `frameworks`, `todo` and `size` (default unlimited) and
`--json` everywhere.

**Outputs:** human-readable checks or a JSON object per command. `doctor`
aggregates the individual checks.

**Guarantees:**
- Detection is based on marker files such as `Cargo.toml`, `package.json`,
  `pyproject.toml`, `go.mod`, `CMakeLists.txt` and lockfiles.
- Reads skip heavy or generated directories; project walks have no file-count
  or depth cap, and `scripts`, `languages`, `frameworks`, `todo` and `size`
  use `--limit` only to cap listed output.
- `ports` lists `EXPOSE` arguments from root Dockerfiles (`Dockerfile*` /
  `*.Dockerfile`) and `ports:` entries from root Compose files (short string
  and long-form `target:` values), in scan order; malformed or unreadable
  container files are skipped.
- `workspace` discovers Cargo (`Cargo.toml` `[workspace].members`), Node
  (`package.json` `workspaces`), Go (`go.work` `use`) and Python (uv/Poetry
  `pyproject.toml`) workspaces, reports sorted members with relative `path`,
  `name`, `version` and `ecosystem`, and merges duplicate dependency versions
  from member manifests with root `Cargo.lock` duplicates per
  `(ecosystem, name)`. Exact paths and `prefix/*` patterns are supported;
  unreadable member manifests are skipped.
- `env` compares key names only across `.env`, `.env.example` and
  `.env.sample` (at most 256 KiB per file) and never includes values in its
  output.
- No project tool is executed and no file is written.

**Failure modes:** missing project markers produce an empty/minimal report, not
a crash; invalid limits or options are usage errors; malformed root
`Cargo.toml`, `package.json` or `pyproject.toml` workspace declarations make
`workspace` exit `2` (a missing workspace returns `is_workspace: false` with
exit `0`); project walks are unlimited by default and `--limit` caps listed
output.

## Layer hooks

`dev` advertises one hook, `post_render`. When enabled in the `layers` config,
the hook appends two lines to the rendered content: `code: <N>` and
`comments: <N>`, aggregated with the same `review lines --all` scan rooted at
the request `cwd`. `pre_fetch` is a no-op. The hook never fails a fetch; an
unreadable or missing directory contributes zero counts.

## `tools`

**Purpose:** report the installed developer tools, environment facts and
toolchain pins.

**Commands:** `versions`/`list` (default), `env`, `path`, `toolchain`.

**Inputs:** the current environment and PATH, optional tool names for `path`;
`--json` for structured output.

**Outputs:** one line per tool or an object keyed by tool name; `env` prints
OS, shell, terminal, CI, locale and PATH facts; `path` reports resolved paths
and duplicate installations; `toolchain` prints pin vs installed comparisons.

**Guarantees:**
- Missing tools do not fail the command; JSON uses `null`.
- Secret-looking environment variables are never printed.
- Versions come from each tool's version command.
- `path` only inspects executable files on PATH and never runs them.
- No tool is installed and no network access is used.

**Failure modes:** a broken tool version command degrades to `not found`/`null`
rather than aborting the whole report.

## `review`

**Purpose:** validate project documents and scripts.

**Commands:** `doc`, `links`, `hygiene` (alias `file-hygiene`), `imports`,
`lines`, `manifest`, `shell`, `changelog`, `toc`, `schema check`, `all`.

**Inputs:** one or more paths, `--format` and `--line` for `doc`, `--shell` and
`--shellcheck` for `shell`, `--check` for `toc`, `--schema` for
`schema check`, `--max-line` for `hygiene`, `--all` for
`links`/`imports`/`lines`/`doc`, `--language`, `--total`, `--by-dir`/`--folders`,
`--summary` and `--metric` for `lines`, `--limit` for `doc`, `links`,
`hygiene`, `imports`, `lines` and `shell` (default unlimited), and `--json`.

**Outputs:** a text result or a JSON report with `path`, `format`, `valid` and
`errors`; `doc --line` adds source line context and `diagnostics` in JSON;
`lines` JSON totals and file/directory entries always include `lines` and
`code_comments`, and `--by-dir` replaces `files` with `directories`.

**Guarantees:**
- File reads are UTF-8 text; most commands cap each file at 4 MiB (smaller
  documented limits apply where noted), while `lines` counts any readable UTF-8
  non-binary file regardless of size.
- `doc` validates directory trees without file-count or depth caps and caps
  validated documents with `--limit`; single-file mode ignores `--limit`; each
  document is limited to 4 MiB.
- Markdown checks are structural (fences, ATX spacing, control characters),
  not a full CommonMark lint.
- `shell` runs the selected interpreter with `-n` only, or `shellcheck` when
  `--shellcheck` is set; `--limit` caps scripts checked and files without a
  shell extension are inspected for a shebang only up to 64 KiB.
- `lines` accepts a file, a directory or `--all`; it counts every readable
  UTF-8 non-binary file regardless of size (no per-file or total read budget),
  prints one block per file headed by name and extension, or per immediate
  directory with `--by-dir`/`--folders` (each directory includes `files: N`),
  and delegates line classification to `reviewers::count`. Unknown text files
  are counted without comment syntax. `--language` filters by detected language
  key, `--total` appends aggregate totals to file or directory blocks using the
  selected text metric, `--metric` selects `code`, `code-comments`
  (aliases `code+comments`, `code_comments`), `blank` or `all` (alias `lines`),
  and `--summary` prints only aggregate totals in text while omitting the
  file/directory arrays in JSON. `--limit` caps listed file or directory blocks
  while totals cover every counted file (summary ignores the limit for totals).
  Directory walks have no file-count or depth cap.
- `imports` scans JavaScript/TypeScript files with an uncapped directory walk,
  caps each file at 4 MiB, checks relative/absolute specifiers for missing
  targets, and reports bare packages, URLs and aliases as external. Extraction
  and resolution are delegated to `reviewers::imports`; `--limit` caps files
  checked and there is no import-count cap.
- `manifest` validates `Cargo.toml` / `package.json` structure and semver
  versions without executing package managers.
- `links` extracts links from Markdown, HTML, CSS, SVG, XML, reStructuredText,
  AsciiDoc, Org, TeX, Typst, BibTeX, Protocol Buffers, JSON/YAML structured
  documents and iCalendar, ignores external URLs and resolves relative paths
  and anchors, including anchors in target files whose format defines them.
  Directory walks have no file-count or depth cap; `--limit` caps files checked
  and there is no link-count cap.
- `hygiene` (alias `file-hygiene`) scans text files with the same uncapped
  directory walk and 4 MiB per-file read cap as `links`/`imports` (`--limit`
  caps files checked in directory mode) and delegates to `reviewers::hygiene`
  (`check_file` and `check_files`) for BOM, CRLF, trailing whitespace, missing
  final newline and lines longer than `--max-line` (default
  `DEFAULT_MAX_LINE_LENGTH`, 120). Exits `2` when issues are found.
- `doc --all`, `links --all`, `imports --all` and `all`/`--all` prefix every
  line of output with the document path; `all` combines document validation
  and links.
- `schema check` supports the documented JSON Schema subset with a strict JSON
  document and a JSON or YAML schema.
- Pure text checks (format validators and structured diagnostics, link and
  heading helpers, import extraction and resolution, JSON Schema instance
  validation, changelog validation, EditorConfig validation, file hygiene and
  env keys) come from the `reviewers` crate; the layer owns argument parsing,
  file reads, path resolution and output rendering.
- Nothing is modified; no network is used.

**Failure modes:** invalid documents and broken links/imports exit with `2`;
document errors include line-aware errors in the JSON report; invalid `lines`
options (unknown `--metric`, missing metric/limit/language value, invalid
`--limit`) exit `2`. A missing interpreter for `shell` is reported as an error.

## `release`

**Purpose:** verify release readiness and version consistency.

**Commands:** `check` (default), `semver [version]`, `notes [version]`.

**Inputs:** `Cargo.toml`, `xfetch-layer.json`, `index.json`, `CHANGELOG.md`;
optional `--path` for `notes`.

**Outputs:** check results or JSON; `semver` validates one version or every
manifest version; `notes` extracts one changelog section as text or JSON.

**Guarantees:**
- Mismatched versions, invalid semver values or missing manifests fail the
  check.
- A missing changelog entry is a warning; `notes` exits `2` when the section is
  absent.
- No tag, commit or publish action is performed.
- Git cleanliness and tag checks belong to the `git` layer
  (`xfetch git release <version>`).

**Failure modes:** invalid semver values exit `2`; mismatched or missing
versions return a failing check with the reasons.

## `summary`

**Purpose:** one-shot overview of the project and key tools.

**Inputs:** the current project directory, the local environment and
`--lines`.

**Outputs:** human-readable lines or one JSON object with `project`, `tools`
and optional `lines` totals.

**Guarantees:**
- Reuses the same read-only detection as `project` and `tools`.
- Missing tools use `null`.
- Git state is not included; use the separate `git` layer.

## `check`

**Purpose:** detect and optionally run the project's formatters, linters and
tests.

**Inputs:** `--list` (default report), `--run`, `--json`.

**Outputs:** detected commands with availability, optional execution results
and exit status.

**Guarantees:**
- Detection covers Cargo, Node scripts, Ruff/pytest, Make, Go, Just, Task,
  Gradle, Maven and configured CMake builds.
- Only detected commands are run; nothing is installed.
- Output is bounded; commands run from the project root.
- `--run` exits `2` if any command fails.

**Failure modes:** missing programs are reported as unavailable; a failing
command includes its stderr in the report.

## `tree`

**Purpose:** display a directory tree for the current project or a given path.

**Inputs:** optional directory path (default: layer request `cwd`),
`--all`/`--unlimited`, `--limit` (default unlimited), `--max-files`,
`--max-depth` (default unlimited), `--hidden`/`-a`, `--dirs-only`/`-d`,
`--no-ignore`, `--follow-symlinks`, `--size`, `--metadata`, `--stats`,
`--details`/`-l`/`--info`, `--ext`/`--extension`, `--exclude-ext`, `--include`,
`--exclude`, `--min-size`, `--max-size`, `--sort name|size|modified`,
`--dirs-first`, `--root-label`, `--no-root`, `--size-format human|bytes`,
`--icons`, `--glyphs`/`--no-glyphs`/`--ascii`, and `--json` or `--jsonl`
(alias `--ndjson`; `--json` and `--jsonl` are mutually exclusive). Value
options also accept `--flag=value`.

**Outputs:** a text tree with Unicode or ASCII connectors, optional icons,
custom or hidden root line, file and recursive directory sizes (human or raw
bytes), optional inline `--details` suffix (`kind, size, modified-UTC, rw|ro`),
metadata/stats blocks and errors; a JSON object with `path`, `entries`,
`truncated`, `truncated_by`, `tree`, `errors` and optional `metadata` and
`stats`; or JSONL lines with one `"record":"entry"` object per entry (`name`,
`path`, `kind`, `depth` and optional `size`, `metadata`, `target`, `glyph` and
`language`) followed by a `"record":"summary"` object (`path`, `entries`,
`truncated`, `truncated_by`, `errors` and optional `stats` and root `metadata`).
JSON entries include `size`, `metadata` and `target` when applicable, and
`glyph` plus optional `language` when icons are enabled. JSONL entry lines carry
the same optional fields plus `depth`.

**Guarantees:**
- Default traversal has no file-count or depth cap. `--limit` (entries),
  `--max-files` (regular/followed files) and `--max-depth` (entry depth with
  top-level entries at depth 1) are explicit opt-in caps. Entries are sorted by
  `name` (default), `size` (descending) or `modified` (newest first),
  optionally grouping directories first.
- `--all` includes hidden entries, disables the heavy-directory skip list,
  enables Unicode connectors and icons, and streams text output via
  `dirrs::visit` when none of `--json`, `--jsonl` or `--size` is set
  (`--details` works in the streaming path). Limits are unlimited by default;
  explicit `--limit`/`--max-files`/`--max-depth` are honored. `--json` and
  `--size` use the full tree model.
- `--details` (aliases `-l`, `--info`) appends an inline
  `  (kind, size, modified-UTC, rw|ro)` suffix after any symlink target in text,
  collects metadata for entries and the root so JSON/JSONL include `metadata`
  objects, and does not print the trailing text `metadata:` block unless
  `--metadata` is also set. It does not enable `--size`: with `--size`, inline
  sizes use `Entry.size` (recursive directory totals and file sizes); otherwise
  they use `Metadata.len` (platform metadata length for directories, file byte
  size for files, symlink metadata when unfollowed). It works with and without
  `--all`; `--all --details` without `--json`, `--jsonl` or `--size` still
  streams text via `dirrs::visit`.
- `--jsonl` (alias `--ndjson`) writes one compact JSON object per line: `entry`
  records (with `path` relative to the root and top-level `depth` 1) followed by
  one `summary` record. `--jsonl` is mutually exclusive with `--json` (usage
  error, exit `2`). With `--all` and without `--size`, JSONL streams via
  `dirrs::visit`; with `--size` (including `--all --size --jsonl`), it uses the
  full `dirrs::scan` tree so recursive directory totals appear in entry `size`;
  without `--all`, it streams unless `--size` is set. Filtering, sorting,
  limits, symlink handling/cycles, skip directories, errors and exit codes are
  shared with the normal tree path; traversal is unlimited by default and
  explicit limits are honored, while `--all` still disables the
  heavy-directory skip list.
- `--root-label`, `--no-root`, `--size-format` and connector style affect text
  output only; JSON/JSONL sizes and metadata lengths are raw bytes and values
  are structured (`kind`, timestamps). `--no-glyphs`/`--ascii` disables icons,
  so JSON/JSONL include `glyph`/`language` only when icons are enabled.
- Hidden entries are skipped unless `--hidden` or `--all`; the heavy project
  directory skip list is applied unless `--no-ignore` or `--all`.
- Symbolic links are shown as `name -> target` without being followed by
  default; `--follow-symlinks` classifies links by target and reports directory
  cycles in `errors`.
- Extension filters are case-insensitive with an optional leading dot;
  `--include` matches non-directory names (`*`, `?`) and `--exclude` prunes
  matching directories; size filters apply to regular/followed files with byte
  or binary K/M/G/T suffixes.
- Scanning, streaming visits, metadata, stats, tree model and base text
  rendering are delegated to the external `dirrs` crate (`scan`, `visit`,
  `Tree`, `Entry`, `Metadata`, `Stats`, `render_text_with`, `format_size`); the
  layer owns CLI parsing, path resolution, filter/option mapping, icon lookup
  through the project language helper, streaming/icon/details text presentation
  and JSON/JSONL rendering. `reviewers` remains a pure in-memory text library
  with no filesystem access and is unchanged; filesystem metadata and scanning
  stay in `dirrs`.
- After the tree and optional truncation marker, `--stats`, `--metadata` and
  `errors:` blocks are appended in that order; the streaming path collects
  metadata lines and summary stats/errors for the same blocks.
- Non-fatal traversal errors from `dirrs` scanning/streaming are exposed in JSON
  (including `truncated_by` reasons `entries`, `files`, `depth` or `null`) and
  in a text `errors:` block.
- Read-only and offline; scans perform filesystem reads only.

**Failure modes:** missing, non-directory or unreadable roots, unknown flags,
missing values, invalid `--limit`/`--max-files`/`--max-depth`/`--sort`/
`--size-format`/size values, `--min-size` greater than `--max-size`, combining
`--json` with `--jsonl`, and two paths exit `2`.

## Boundaries

- Git inspection is in the separate `git` layer, not in `dev`.
- Security inventory, hashing, signing and file metadata are in the `security`
  layer.
- `dev` may point at files but must not expose secrets, hash or sign artifacts.
