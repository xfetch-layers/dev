# review feature

[Español](../../es/features/review.md)

Validates documents, Markdown links, shell scripts, changelogs, tables of
contents and JSON against a JSON Schema subset. Read-only and offline.

## Command morphology

```text
xfetch dev review doc <path> [--format auto|json|jsonc|toml|markdown] [--json]
xfetch dev review links <path> [--json]
xfetch dev review shell <path>... [--shell bash|sh|zsh] [--json]
xfetch dev review changelog [path] [--json]
xfetch dev review toc <path> [--check] [--json]
xfetch dev review schema check <doc> --schema <file> [--json]
```

`xfetch dev review --help` (or `-h`, `help`) prints feature help. Running
`xfetch dev review` without a command is a usage error. Every subcommand
accepts `-h`/`--help`, supports `--json` and exits with code `2` on validation
failures.

Common behavior:

- One path argument is accepted by `doc`, `links`, `changelog` and `toc`;
  `shell` accepts one or more paths; `schema` accepts one document plus one
  schema file.
- Relative paths resolve against the layer request working directory.
- Files are limited to 4 MiB unless a command documents a smaller limit and
  must be valid UTF-8.
- Text results go to stdout. Argument and file-access errors are returned as
  errors (exit `2`, diagnostics on stderr); validation reports are written to
  stdout and exit `2` when invalid.
- Nothing is modified and no network access is used. Only `review shell` runs
  an external program and only with `-n` (syntax check).

## `review doc`

```text
xfetch dev review doc <path> [--format auto|json|jsonc|toml|markdown] [--json]
```

Validates one document. `--format` accepts `auto`, `json`, `jsonc`, `toml`,
`markdown` or `md`; both `--format <value>` and `--format=<value>` are
supported. When omitted or `auto`, the format is inferred from the extension:

| Extension | Format |
| --- | --- |
| `.json` | `json` |
| `.jsonc` | `jsonc` |
| `.toml` | `toml` |
| `.md`, `.markdown` | `markdown` |

An unknown extension with `auto` is an error. The path must exist, be a file
and be at most 4 MiB. Invalid UTF-8 is reported as a validation error rather
than an access error. Extra positional paths, missing paths and unsupported
formats exit `2`.

Format checks:

- `json`: strict JSON parse (`serde_json`).
- `jsonc`: strips comments (`json_comments`) and then parses as strict JSON.
- `toml`: TOML parse.
- `markdown`: structural check only, not a full CommonMark linter:
  - fenced code blocks opened with three or more backticks or tildes must be
    closed by a fence of the same character with at least the opening length;
    an unclosed fence is reported at its opening line;
  - ATX headings at column 0 need a space or tab after the `#` characters
    (unless empty) and at most six `#` characters;
  - control characters other than tab are rejected.

Text output: `ok: <path> (<format>)`, or `invalid: <path> (<format>)` followed
by `- <error>` lines.

JSON report:

```json
{
  "path": "README.md",
  "format": "markdown",
  "valid": false,
  "errors": ["line 2: unclosed fenced code block"]
}
```

Errors from JSON/TOML parsers are prefixed with `JSON:` or `TOML:`. Exit code
is `0` when `valid` is true and `2` otherwise.

## `review links`

```text
xfetch dev review links <path> [--json]
```

Checks relative Markdown links and heading anchors. `<path>` may be a Markdown
file or a directory; directories are walked up to 500 Markdown files
(`.md`, `.markdown`), depth 12, skipping `.git`, `target`, `node_modules` and
`vendor`. No Markdown files is an error. Each file is read up to 4 MiB.

Behavior:

- Fenced code blocks (lines starting with ` ``` `) are ignored.
- Links are extracted from reference definitions (`[label]: target`) and from
  inline links (a closing square bracket followed by `(` and the target),
  including angle-bracket targets wrapped in `<` and `>`.
- External targets are ignored: `http://`, `https://`, `mailto:`, `tel:`,
  `ftp:`, `//`, `data:`.
- Query strings and `#anchor` fragments are split from the target.
- A same-file `#anchor` must match a heading slug. Slugs are lowercase ASCII
  alphanumerics; whitespace, `-` and `_` collapse to `-`; other characters are
  dropped; repeated headings get `-1`, `-2`, ... suffixes.
- A relative path target must exist on disk; links to another file are not
  checked for anchors.
- At most 5,000 links are counted.

Text output: `ok: N link(s) in M file(s)`, or `N broken link(s) of T in M
file(s)` followed by `file:line link (reason)` lines.

JSON report:

```json
{
  "files": 3,
  "links": 42,
  "broken": [
    {
      "file": "docs/guide.md",
      "line": 7,
      "link": "missing.md",
      "reason": "missing file"
    }
  ]
}
```

`reason` is `missing file` or `missing anchor`. Exit code is `0` when no links
are broken, `2` otherwise.

## `review shell`

```text
xfetch dev review shell <path>... [--shell bash|sh|zsh] [--json]
```

Syntax-checks shell scripts with `<shell> -n`. One or more paths are required;
each may be a file or a directory. `--shell` defaults to `bash`, also accepts
`sh` and `zsh`, and supports `--shell <value>` and `--shell=<value>`. The
interpreter must exist on `PATH`; unsupported or missing interpreters are
errors.

Collected files:

- files with extension `.sh`, `.bash` or `.zsh`;
- files up to 64 KiB whose first line starts with `#!` and contains `sh`;
- directories are walked recursively, skipping `.git`, `target`,
  `node_modules` and `vendor`;
- at most 200 files are checked across all paths.

If no shell scripts are found, the command errors. Each file is passed to
`<shell> -n <file>`; nothing is executed. Captured output is bounded to 96 KiB.

Text output: `ok: N script(s)`, or `invalid: X of N script(s)` followed by the
path and stderr of each failing file.

JSON report:

```json
{
  "files": 2,
  "invalid": 1,
  "results": [
    {
      "path": "/path/to/script.sh",
      "valid": false,
      "error": "script.sh: line 3: syntax error"
    }
  ]
}
```

`error` is `null` when valid. Exit code is `0` when `invalid` is zero, `2`
otherwise (including argument or interpreter errors).

## `review changelog`

```text
xfetch dev review changelog [path] [--json]
```

Validates a Keep a Changelog file. The default path is `CHANGELOG.md`; the file
is read up to 256 KiB and fenced code blocks are ignored.

Rules:

- A top-level title `# ...` (starting with `# `) is required.
- `## ` version headings are parsed as `[version]` or as the first
  whitespace-separated token; a bracketed version may be followed by a date in
  parentheses.
- `Unreleased` (case-insensitive) does not need a date.
- Other versions need a `YYYY-MM-DD` date with month 1–12, day 1–31 and year
  >= 1970.
- `### ` change sections must be one of `Added`, `Changed`, `Deprecated`,
  `Removed`, `Fixed` or `Security` (case-insensitive; text after ` - ` is
  allowed).
- Missing title, empty version headings, missing/invalid dates and unknown
  sections are errors.

Text output: `ok: <path> (N version(s))`, or `invalid: <path>` followed by
`- <error>` lines.

JSON report:

```json
{
  "path": "/path/to/CHANGELOG.md",
  "valid": true,
  "versions": [
    { "version": "Unreleased", "date": null },
    { "version": "0.2.0", "date": "2026-12-15" }
  ],
  "errors": []
}
```

Exit code is `0` when valid, `2` otherwise.

## `review toc`

```text
xfetch dev review toc <path> [--check] [--json]
```

Prints a table of contents for a Markdown file, or verifies same-file anchor
links with `--check`. The file is read up to 4 MiB.

Headings are lines starting with one to six `#` characters (outside fenced code
blocks) followed by a non-empty title. Slugs use the same algorithm as
`review links`: lowercase ASCII alphanumerics, whitespace/`-`/`_` collapsed to
`-`, repeated headings suffixed `-1`, `-2`, ....

Without `--check` the command renders two-space-indented Markdown bullets:

```text
- [Dev layer overview](#dev-layer-overview)
  - [Features](#features)
```

JSON output without `--check`:

```json
{
  "path": "/path/to/README.md",
  "headings": [
    { "level": 1, "text": "Dev layer overview", "slug": "dev-layer-overview" }
  ],
  "toc": "- [Dev layer overview](#dev-layer-overview)"
}
```

With `--check`, every same-file anchor link (`#...`) in the raw file is compared
with the known heading slugs; missing anchors are listed in `missing_anchors`.
JSON output for `--check`:

```json
{
  "path": "/path/to/README.md",
  "headings": 2,
  "missing_anchors": ["does-not-exist"]
}
```

Text output for `--check`: `ok: N heading(s), all anchors resolve`, or
`N missing anchor(s)` followed by `- #anchor` lines. Exit code is `0` when
all anchors resolve, `2` otherwise (including missing path errors). Without
`--check`, exit code is `0`.

## `review schema check`

```text
xfetch dev review schema check <doc> --schema <file> [--json]
```

Validates a JSON document against a JSON Schema subset. The literal `check`
action is required; `--schema` is required and accepts `--schema <file>` or
`--schema=<file>`. Exactly one document path is accepted. Both files are read
up to 4 MiB, must be valid UTF-8 and are parsed as strict JSON; parse or access
errors are reported as errors (exit `2`, stderr).

Supported schema keywords:

- `type`: a type name or an array of names; supported names are `object`,
  `array`, `string`, `number`, `integer`, `boolean`, `null` (unknown type
  names match anything);
- `required`, `properties`, `additionalProperties: false` for objects;
- `items` for arrays;
- `enum`, `const` for any value;
- `minLength`, `maxLength` measured in characters for strings;
- `minimum`, `maximum` for numbers.

Error paths use `$`, `$.key` and `$[index]` notation. Text output:
`ok: <doc> matches <schema>`, or `invalid: <doc>` followed by `- <error>`
lines.

JSON report:

```json
{
  "document": "/path/to/manifest.json",
  "schema": "/path/to/schema.json",
  "valid": false,
  "errors": ["$: missing required property 'version'"]
}
```

Exit code is `0` when valid, `2` otherwise.

## Related documents

- [Overview](../01-overview.md)
- [Usage](../02-usage.md)
- [Feature contracts](../03-feature-contracts.md)
- [Layer structure](../structure.md)
- [review in Spanish](../../es/features/review.md)
