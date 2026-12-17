# Dev feature contracts

The `dev` layer is one feature-first crate with six vertical slices under
`src/features/`. Every feature implements the internal `Feature` trait
(`name`, `summary`, `run`, `describe`) and exposes a `static FEATURE`; the
layer runner in `layer.rs` handles the protocol and delegates.

This page defines what each feature promises. The detailed command syntax and
complete command morphology are in [Usage](02-usage.md) and the per-feature
references under [features/](features/) ([project](features/project.md),
[tools](features/tools.md), [review](features/review.md),
[release](features/release.md), [summary](features/summary.md),
[check](features/check.md)); the module layout is in
[Layer structure](structure.md).

## Common contract

Every feature:

- accepts `-h`/`--help` and prints its own help;
- accepts `--json` where it produces structured data;
- prints results to stdout and diagnostics to stderr;
- resolves relative paths against the layer request working directory;
- returns exit code `2` for invalid input or validation failures;
- performs only bounded reads and bounded subprocess output;
- does not write project files, install tools, use the network or read secrets.

## `project`

**Purpose:** report facts about the current project without modifying it.

**Commands:** `detect` (default), `doctor`, `readme`, `license`,
`editorconfig`, `structure`, `gitignore`, `todo`, `scripts`, `languages`, `frameworks`, `size`, `container`,
`workspace`, `deps`, `ci`.

**Inputs:** the project directory (layer request `cwd`), plus `--limit` for
`size` (default 15) and `--json` everywhere.

**Outputs:** human-readable checks or a JSON object per command. `doctor`
aggregates the individual checks.

**Guarantees:**
- Detection is based on marker files such as `Cargo.toml`, `package.json`,
  `pyproject.toml`, `go.mod`, `CMakeLists.txt` and lockfiles.
- Reads skip heavy or generated directories and are bounded.
- No project tool is executed and no file is written.

**Failure modes:** missing project markers produce an empty/minimal report, not
a crash; invalid limits are usage errors; `size` and `todo` never follow
unbounded trees.

## `tools`

**Purpose:** report the installed developer tools, environment facts and
toolchain pins.

**Commands:** `versions`/`list` (default), `env`, `toolchain`.

**Inputs:** the current environment and PATH; `--json` for structured output.

**Outputs:** one line per tool or an object keyed by tool name; `env` prints
OS, shell, terminal, CI, locale and PATH facts; `toolchain` prints pin vs
installed comparisons.

**Guarantees:**
- Missing tools do not fail the command; JSON uses `null`.
- Secret-looking environment variables are never printed.
- Versions come from each tool's version command.
- No tool is installed and no network access is used.

**Failure modes:** a broken tool version command degrades to `not found`/`null`
rather than aborting the whole report.

## `review`

**Purpose:** validate project documents and scripts.

**Commands:** `doc`, `links`, `shell`, `changelog`, `toc`, `schema check`.

**Inputs:** one or more paths, `--format` and `--line` for `doc`, `--shell`
for `shell`, `--check` for `toc`, `--schema` for `schema check`, and `--json`.

**Outputs:** a text result or a JSON report with `path`, `format`, `valid` and
`errors`; `doc --line` adds source line context and `diagnostics` in JSON.

**Guarantees:**
- Files are limited to 4 MiB and must be valid UTF-8.
- Markdown checks are structural (fences, ATX spacing, control characters),
  not a full CommonMark lint.
- `shell` runs the selected interpreter with `-n` only.
- `links` extracts links from Markdown, HTML, CSS, SVG, XML, reStructuredText,
  AsciiDoc, Org, TeX, Typst, BibTeX, Protocol Buffers, JSON/YAML structured
  documents and iCalendar, ignores external URLs and resolves relative paths
  and anchors, including anchors in target files whose format defines them.
- `doc --all`, `links --all` and `all`/`--all` prefix every result line with the
  document path; `all` combines document validation and link checking.
- `schema check` supports the documented JSON Schema subset with a strict JSON
  document and a JSON or YAML schema.
- Pure text checks (format validators and structured diagnostics, link and
  heading helpers, JSON Schema instance validation, changelog validation and
  EditorConfig validation) come from the `reviewers` crate; the layer owns
  argument parsing, bounded reads, path resolution and output rendering.
- Nothing is modified; no network is used.

**Failure modes:** invalid documents exit with `2` and include line-aware
errors in the JSON report. A missing interpreter for `shell` is reported as an
error.

## `release`

**Purpose:** verify release readiness and version consistency.

**Commands:** `check` (default), `semver [version]`.

**Inputs:** `Cargo.toml`, `xfetch-layer.json`, `index.json`, `CHANGELOG.md`.

**Outputs:** check results or JSON; `semver` validates one version or every
manifest version.

**Guarantees:**
- Mismatched versions or missing manifests fail the check.
- A missing changelog entry is a warning.
- No tag, commit or publish action is performed.
- Git cleanliness and tag checks belong to the `git` layer
  (`xfetch git release <version>`).

**Failure modes:** invalid semver values exit `2`; mismatched or missing
versions return a failing check with the reasons.

## `summary`

**Purpose:** one-shot overview of the project and key tools.

**Inputs:** the current project directory and the local environment.

**Outputs:** human-readable lines or one JSON object with `project` and
`tools`.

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
- Detection covers Cargo, Node scripts, Ruff/pytest and Make.
- Only detected commands are run; nothing is installed.
- Output is bounded; commands run from the project root.
- `--run` exits `2` if any command fails.

**Failure modes:** missing programs are reported as unavailable; a failing
command includes its stderr in the report.

## Boundaries

- Git inspection is in the separate `git` layer, not in `dev`.
- Security inventory, hashing, signing and file metadata are in the `security`
  layer.
- `dev` may point at files but must not read secrets, hash or sign artifacts.
