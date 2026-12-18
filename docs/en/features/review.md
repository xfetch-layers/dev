# review feature

[Español](../../es/features/review.md)

Validates documents, API and schema contracts, file links, plain-text file
hygiene, relative JavaScript/TypeScript imports, shell scripts, changelogs,
tables of contents and JSON against a JSON Schema subset. Read-only and
offline.

## Command morphology

```text
xfetch dev review doc <path> [--all] [--format auto|<format>] [--json] [--line]
xfetch dev review links <path> [--all] [--json]
xfetch dev review hygiene <path> [--max-line N] [--json]
xfetch dev review file-hygiene <path> [--max-line N] [--json]
xfetch dev review imports <path> [--all] [--json]
xfetch dev review lines <path> [--language <list>] [--total] [--json] [--limit N]
xfetch dev review lines --all [--language <list>] [--total] [--json] [--limit N]
xfetch dev review manifest [path] [--json]
xfetch dev review all <path> [--json] [--line]
xfetch dev review shell <path>... [--shell bash|sh|zsh] [--shellcheck] [--json]
xfetch dev review changelog [path] [--json]
xfetch dev review toc <path> [--check] [--json]
xfetch dev review schema check <doc> --schema <file> [--json]
```

`xfetch dev review --help` (or `-h`, `help`) prints feature help. Running
`xfetch dev review` without a command is a usage error. Every subcommand
accepts `-h`/`--help`, supports `--json` and exits with code `2` on validation
failures.

Common behavior:

- One path argument is accepted by `doc`, `links`, `hygiene` (alias
  `file-hygiene`), `imports`, `lines`, `manifest`, `all`, `changelog` and
  `toc`; `shell` accepts one or more paths; `schema` accepts one document plus
  one schema file. `lines` accepts a file or directory, or `--all` to scan the
  current directory; `manifest` defaults to project manifests.
- Relative paths resolve against the layer request working directory.
- Files are limited to 4 MiB unless a command documents a smaller limit and
  must be valid UTF-8.
- Text results go to stdout. Argument and file-access errors are returned as
  errors (exit `2`, diagnostics on stderr); validation reports are written to
  stdout and exit `2` when invalid.
- Nothing is modified and no network access is used. Only `review shell` runs
  an external program: `<shell> -n` (syntax check) or `shellcheck` with
  `--shellcheck`.

## `review doc`

```text
xfetch dev review doc <path> [--all] [--format auto|<format>] [--json] [--line]
```

Validates one document, or every document matching the format inside a
directory. `--format` accepts `auto` or any format name below; both
`--format <value>` and `--format=<value>` are supported. When omitted or
`auto`, the format is inferred from the filename or extension (case-insensitive):

`--line` adds source context to validation errors: each error whose message
includes a line number is followed by the previous, offending and next source
lines, marking the offending line with `>`. With `--json`, `--line` adds a
`diagnostics` array whose entries contain `message`, `line`, `source` and
`context` (`line` and `text` per context line).

| Extensions / filenames | Format |
| --- | --- |
| `.openapi`, `openapi.json`, `openapi.yaml`, `openapi.yml`, `swagger.json`, `swagger.yaml`, `swagger.yml` | `openapi` |
| `.asyncapi`, `asyncapi.json`, `asyncapi.yaml`, `asyncapi.yml` | `asyncapi` |
| `.jsonschema`, `.schema`, `*.schema.json`, `*.schema.yaml`, `*.schema.yml` | `jsonschema` |
| `.json`, `.geojson`, `.webmanifest`, `.ipynb`, `.har`, `.avsc` | `json` |
| `.jsonc` | `jsonc` |
| `.json5` | `json5` |
| `.jsonl`, `.ndjson` | `jsonl` |
| `.toml`, `Cargo.lock` | `toml` |
| `.yaml`, `.yml` | `yaml` |
| `.md`, `.markdown`, `.mdown`, `.mkd`, `.mdx` | `md` |
| `.xml`, `.xhtml`, `.xsl`, `.xslt`, `.rss`, `.atom`, `.plist`, `.csproj`, `.vbproj`, `.fsproj`, `.props`, `.targets`, `.xaml`, `.xsd`, `.wsdl`, `.resx`, `.gpx`, `.kml`, `.xul`, `.xht` | `xml` |
| `.svg` | `svg` |
| `.ini`, `.cfg`, `.conf`, `.editorconfig`, `.desktop`, `.gitconfig`, `.npmrc` | `ini` |
| `.properties` | `properties` |
| `.env`, `.env.*`, `*.env` | `env` |
| `.csv` | `csv` |
| `.tsv`, `.tab` | `tsv` |
| `.hcl`, `.tf`, `.tfvars`, `.nomad` | `hcl` |
| `.kdl` | `kdl` |
| `.graphql`, `.gql` | `graphql` |
| `.sql`, `.ddl`, `.dml` | `sql` |
| `.proto` | `proto` |
| `.html`, `.htm`, `.shtml` | `html` |
| `.rst`, `.rest` | `rst` |
| `.adoc`, `.asciidoc` | `adoc` |
| `.org` | `org` |
| `.tex`, `.latex`, `.sty`, `.cls` | `tex` |
| `.typ` | `typ` |
| `.txt`, `.text`, `.log` | `text` |
| `.po`, `.pot` | `po` |
| `.bib`, `.bibtex` | `bib` |
| `.diff`, `.patch` | `diff` |
| `.srt` | `srt` |
| `.vtt` | `vtt` |
| `.ics`, `.ical`, `.ifb` | `ics` |
| `.css`, `.scss`, `.less` | `css` |
| `.dockerfile`, `.containerfile`, `Dockerfile`, `Containerfile` | `dockerfile` |
| `.ron` | `ron` |

A file is validated with the inferred or explicit format. A directory requires
`--all` or an explicit `--format` (not `auto`) and validates every matching
file, walking up to 500 files to depth 12 and skipping `.git`, `target`,
`node_modules` and `vendor`. With `--all`, each file is validated with its
inferred format and every text result starts with the document path
(`path: ok (format)` or `path: - error`); if `--format` is also given, it
filters the documents. In JSON, every result includes its `format`. An unknown
extension with `auto`, an empty directory match, extra positional paths, missing
paths and unsupported formats exit `2`. Each file is limited to 4 MiB; invalid
UTF-8 is reported as a validation error rather than an access error. A UTF-8 BOM
is ignored.

Format checks (validators come from the external `reviewers` crate, pure `std` with no external dependencies):

- `openapi`: JSON or YAML OpenAPI 3.x; checks `info`, `paths`, operations,
  path parameters, duplicate `operationId`, responses, `components.schemas` and
  resolves internal `$ref` pointers.
- `asyncapi`: JSON or YAML AsyncAPI 2.x/3.x; checks versions, channels,
  parameter templates, operations, messages/payload schemas, components and
  resolves internal `$ref` pointers.
- `jsonschema`: JSON or YAML JSON Schema; structural checks and resolution of
  internal `$ref` pointers.
- `json`: strict JSON parse with duplicate-key detection.
- `jsonc`: strips comments (preserving strings) and parses as strict JSON.
- `json5`: JSON5 parse (comments, trailing commas, single quotes, unquoted
  keys, hex, `Infinity` and `NaN`).
- `jsonl`: one strict JSON value per non-empty line.
- `toml`: tables, array-of-tables, inline tables, arrays, strings and
  duplicate-key checks.
- `yaml`: parses every document in the stream, including mappings, sequences,
  flow collections, anchors and aliases, with duplicate-key checks.
- `xml`: well-formed XML scanner with tags, attributes, comments, CDATA,
  processing instructions, DOCTYPE, entities and a single root element.
- `svg`: XML well-formedness, root `<svg>`, unique IDs and resolution of
  internal `href="#id"` / `url(#id)` references.
- `ini`: sections, keys, key/value delimiters, continuations and quotes.
- `properties`: rejects empty keys, continuation at end of file and duplicate
  keys.
- `env`: `KEY=VALUE` lines, optional `export `, valid variable names, balanced
  single/double quoted values (single-line or multi-line) and duplicate keys.
- `csv` / `tsv`: RFC 4180-style quoted fields, unclosed quotes and consistent
  field count across records.
- `hcl`: strings, heredocs, comments and balanced delimiters.
- `kdl`: strings, raw strings, comments, type annotations and balanced nodes.
- `graphql`: query or schema parse with duplicate field/type/argument checks
  and unresolved fragment detection.
- `sql`: token-aware parser with comments, strings, balanced parentheses,
  statement balance and incomplete `SELECT`/`FROM` checks.
- `proto`: proto2/proto3 messages, enums, oneofs, services, extensions,
  duplicate names/field numbers and reserved enum numbering.
- `html`: tag nesting with void/optional-end elements, comments, declarations,
  duplicate attributes/IDs and unresolved `href="#id"`/`for` references.
- `rst`: section underline width, duplicate labels and unresolved internal
  references (`name_`, `:ref:`).
- `adoc`: block delimiter balance (`----`, `....`, `====`, `****`, `____`,
  `++++`, `////`, `|===`; comments skipped), duplicate anchors and unresolved
  cross-references (`<<id>>`, `xref:id[...]`).
- `org`: `#+BEGIN_*` / `#+END_*` balance, duplicate anchors (`#+NAME:`,
  `:CUSTOM_ID:`, `<<target>>`) and unresolved `[[#id]]` links.
- `tex`: brace balance, `\begin{env}` / `\end{env}` matching, duplicate labels
  and unresolved `\ref`-family references.
- `typ`: delimiter balance (`()`, `[]`, `{}`) ignoring strings and comments,
  duplicate `<label>` anchors and unresolved `@label` references.
- `md`: structural health check, not a full CommonMark linter:
  - a level-1 heading (`# Title`) is required;
  - heading levels cannot jump more than one level and duplicate heading
    anchors are reported;
  - fenced code blocks opened with three or more backticks or tildes must be
    closed by a fence of the same character with at least the opening length;
    an unclosed fence is reported at its opening line;
  - inline code spans opened with a backtick run must be closed by a run of the
    same length (they may span lines);
  - `*`/`**`, `_`/`__` and `~~` emphasis markers must be balanced per
    paragraph; list bullets, thematic breaks and intraword underscores are
    ignored;
  - YAML front matter delimited by `---` is skipped;
  - ATX headings at column 0 need a space or tab after the `#` characters
    (unless empty) and at most six `#` characters;
  - pipe tables need a delimiter row and consistent column counts;
  - defined reference links and footnotes must resolve and definitions must be
    used;
  - control characters other than tab are rejected.
- `po`: gettext entries (`msgctxt`, `msgid`, `msgid_plural`, `msgstr`,
  `msgstr[N]`), duplicate entries, placeholder and plural consistency.
- `bib`: BibTeX entries, unique keys, balanced values and field separators.
- `diff`: unified diff hunk headers and line counts.
- `srt` / `vtt`: cue timing, ordering and required headers/structure.
- `ics`: `VCALENDAR` envelope, `BEGIN`/`END` matching, unique `UID`, dates and
  required event properties.
- `css`: comments, strings, balanced blocks/parentheses and declarations.
- `dockerfile`: valid instructions, `FROM` requirement, stage aliases, duplicate
  stage names and `COPY --from` references.
- `ron`: structural parse of structs, tuples, lists, maps, strings and nested
  comments.
- `text`: rejects control characters other than tab.

Single-file text output: `ok: <path> (md)`, or `invalid: <path> (md)` followed
by `- <error>` lines. With `--line`, each error with a known line number is
followed by the previous, offending and next source lines:

```text
invalid: README.md (md)
- line 2: unclosed fenced code block
    1 | # Title
  > 2 | ```
    3 |
```

Directory text output: `ok: N file(s) in <path> (md)`, or
`invalid: X of N file(s) in <path> (md)` followed by each invalid file and its
errors.

Single-file JSON report:

```json
{
  "path": "README.md",
  "format": "md",
  "valid": false,
  "errors": ["line 2: unclosed fenced code block"]
}
```

Directory JSON report:

```json
{
  "path": "docs",
  "format": "md",
  "valid": false,
  "files": 3,
  "invalid": 1,
  "results": [
    {
      "path": "docs/guide.md",
      "valid": false,
      "errors": ["missing level-1 heading (use '# Title')"]
    }
  ]
}
```

When `--line` is combined with `--json`, each report also includes a
`diagnostics` array with `message`, `line`, `source` and `context` entries.

Parse errors from the JSON and TOML validators are prefixed with `JSON:` or
`TOML:`. Exit code is `0` when every validated file is valid and `2` otherwise.

## `review links`

```text
xfetch dev review links <path> [--all] [--json]
```

Checks relative file links and anchors. `<path>` may be a supported file or a
directory; directories are walked up to 500 supported files, depth 12, skipping
`.git`, `target`, `node_modules` and `vendor`. No supported files is an error.
Each file is read up to 4 MiB.

Supported formats and extracted links:

- Markdown (`.md`, `.markdown`): reference definitions (`[label]: target`) and
  inline links (a closing square bracket followed by `(` and the target),
  including angle-bracket targets wrapped in `<` and optional titles. Front
  matter, fenced code blocks and inline code spans are ignored.
- HTML: `href` and `src` attributes, skipping comments, declarations and raw
  `script`/`style` contents. Anchors come from `id` attributes and `name` on
  `<a>`.
- CSS (`.css`, `.scss`, `.less`): `url(...)` and `@import`, skipping comments and
  string contents; fragment-only `url(#...)` references are not counted.
- SVG and XML: `href`, `xlink:href` (any namespaced `*:href`) and `src`
  attributes. Anchors come from `id` attributes.
- reStructuredText (`.rst`, `.rest`): embedded hyperlinks
  (`` `text <target>`_ ``), image/figure/include/literalinclude directives,
  standalone targets (`.. _name: target`, `.. __: target`, `__ target`),
  same-file references (`target_`, `` `target`_ ``, `:ref:`) and Sphinx
  `:doc:`/`:download:` roles. Anchors come from explicit labels and heading
  slugs.
- AsciiDoc (`.adoc`, `.asciidoc`): `link:`, `xref:`, `<<target>>`, `image::`,
  `image:` and `include::` macros. Anchors come from `[[id]]`, `[#id]`,
  `anchor:id[]` and heading IDs.
- Org (`.org`): `[[target]]` file, URL, custom-ID and headline links. Anchors
  come from `#+NAME:`, `:CUSTOM_ID:`, `:ID:`, `<<target>>` radio targets and
  headings.
- TeX (`.tex`, `.latex`, `.sty`, `.cls`): `\href`, `\url`, `\nolinkurl`,
  `\includegraphics`, `\input`, `\include`, `\lstinputlisting`,
  `\verbatiminput`, `\hyperref`, `\hyperlink` and label references (`\ref`,
  `\eqref`, `\pageref`, `\autoref`, `\vref`, `\cref`, `\Cref`,
  `\nameref`). Anchors come from `\label` and `\hypertarget`.
- Typst (`.typ`): `#link`, `#image`, `#include`, `#import` (package imports
  starting with `@` are skipped), `#read`, `#bibliography`, `#ref(<label>)`
  and `@label` references. Anchors come from `<label>`.
- BibTeX (`.bib`, `.bibtex`): `url` and `file` fields and `\url{...}`
  occurrences inside field values.
- Protocol Buffers (`.proto`): `import`, `import public` and `import weak`
  paths.
- Structured documents (OpenAPI, AsyncAPI, JSON Schema, JSON, JSONC, JSON5,
  JSON Lines and YAML): non-fragment `$ref` targets; same-file `#...` refs are
  ignored here and handled by `review doc`.
- iCalendar (`.ics`, `.ical`, `.ifb`): `URL`, `SOURCE`, `ATTACH`, `IMAGE` and
  `CONFERENCE` property values.

Behavior:

- External targets are ignored: `http://`, `https://`, `mailto:`, `tel:`,
  `ftp:`, `//`, `data:`, `javascript:` and `blob:`.
- Query strings and `#anchor` fragments are split from the target.
- A same-file `#anchor` is validated against each format's anchors: Markdown
  heading slugs, HTML `id` and `<a name>`, SVG/XML `id`, RST labels/heading
  slugs, AsciiDoc explicit anchors/heading IDs, Org names/custom IDs/IDs/radio
  targets/headings, TeX `\label`/`\hypertarget` and Typst `<label>`. Markdown
  slugs are lowercase ASCII alphanumerics; whitespace, `-` and `_` collapse to
  `-`; other characters are dropped; repeated headings get `-1`, `-2`, ...
  suffixes.
- A relative path target must exist on disk. If the target exists, includes an
  `#anchor` and its detected format defines anchors (Markdown, HTML, SVG, XML,
  reStructuredText, AsciiDoc, Org, TeX or Typst), the anchor is checked against
  the target file's anchors; targets in other formats or unreadable targets are
  treated as existing without anchor verification.
- At most 5,000 links are counted.
- With `--all`, every extracted link is printed, including valid and external
  links, as `file:line target (status)`. Status is `ok`, `external`,
  `missing file` or `missing anchor`.

Text output: `ok: N link(s) in M file(s)`, or `N broken link(s) of T in M
file(s)` followed by `file:line link (reason)` lines. With `--all`, every link
is printed as `file:line target (status)` and the document path always comes
first.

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

`reason` is `missing file` or `missing anchor`. With `--all`, the report also
contains `valid` and an `entries` array with `file`, `line`, `link` and `status`
for every link. Exit code is `0` when no links are broken, `2` otherwise.

## `review hygiene`

```text
xfetch dev review hygiene <path> [--max-line N] [--json]
xfetch dev review file-hygiene <path> [--max-line N] [--json]
```

Checks plain-text hygiene using `reviewers::hygiene` (`check_file` for one
file and `check_files` for directory batches; the library owns issue checks,
per-file reports and aggregation). `file-hygiene` is an alias. `<path>` may be
a file or directory with the same traversal and read limits as `review links`
(500 files, depth 12, 4 MiB per file; binary and non-UTF-8 files are skipped in
directories, while an explicit invalid file is an error). `--max-line N` (or
`--max-line=N`) sets the maximum line length in characters (default
`DEFAULT_MAX_LINE_LENGTH`, 120); zero or a non-numeric value is a usage error.

Checks performed, in output order: a leading UTF-8 BOM on line 1, CRLF line
endings per line, trailing spaces or tabs per line, lines longer than
`--max-line` characters, and a missing final newline on the last line of a
non-empty file. Issue kinds are `bom`, `crlf`, `trailing-whitespace`,
`long-line` and `missing-final-newline`.

Single-file JSON report:

```json
{
  "path": "/path/to/file",
  "max_line": 120,
  "valid": false,
  "issues": [
    { "line": 2, "kind": "trailing-whitespace", "message": "line 2: trailing whitespace" }
  ]
}
```

Directory JSON report (only files with issues appear in `results`):

```json
{
  "path": "/path/to/dir",
  "max_line": 120,
  "valid": false,
  "files": 3,
  "invalid": 1,
  "issues": 2,
  "results": [
    {
      "path": "src/lib.rs",
      "valid": false,
      "issues": [
        { "line": 2, "kind": "crlf", "message": "line 2: CRLF line ending" }
      ]
    }
  ]
}
```

`files` is the number of text files scanned, `invalid` the files with issues,
and `issues` the total issue count. Single-file text output is `ok: <path>` or
`invalid: <path>` followed by `- <message>` lines. Directory text output is
`ok: N file(s) in <path>` or `invalid: X of N file(s) in <path>` followed by
each offending file path and its `- <message>` lines. Exit code is `0` when
clean and `2` when issues are found.

## `review imports`

```text
xfetch dev review imports <path> [--all] [--json]
```

Checks relative imports in JavaScript and TypeScript source files using
`reviewers::imports`. `<path>` may be a supported file or a directory;
directories are walked up to 500 supported files, depth 12, skipping `.git`,
`target`, `node_modules` and `vendor`. Supported extensions are `.js`, `.jsx`,
`.mjs`, `.cjs`, `.ts`, `.tsx`, `.mts` and `.cts`. No supported files is an
error. Each file is read up to 4 MiB.

Extraction recognizes static `import` declarations, `export ... from`
re-exports, `require()` calls and dynamic `import()`, skipping comments,
string/regex contents and member accesses. Bare packages, `node:*` specifiers,
URLs and path aliases are classified as external; only relative and absolute
specifiers are resolved on disk. Resolution checks the exact path, source
extensions, `index.*` fallbacks and TypeScript replacements for
`.js`/`.jsx`/`.mjs`/`.cjs` specifiers after stripping `?query` and `#fragment`.

At most 5,000 imports are counted. With `--all`, every extracted import is
printed including valid and external imports as
`file:line [kind] specifier (status)`, with status `ok`, `external` or
`missing`.

Text output: `ok: N import(s) in M file(s)`, or
`N broken import(s) of T in M file(s)` followed by
`file:line [kind] specifier (missing file)` lines.

JSON report:

```json
{
  "files": 3,
  "imports": 12,
  "broken": [
    {
      "file": "src/index.ts",
      "line": 2,
      "import": "./missing",
      "kind": "import",
      "reason": "missing file"
    }
  ]
}
```

`kind` is `import`, `export`, `require` or `dynamic`. With `--all`, the report
also contains `valid` and an `entries` array with `file`, `line`, `import`,
`kind` and `status` for every import. Exit code is `0` when no imports are
broken, `2` otherwise.

## `review lines`

```text
xfetch dev review lines <path> [--language <list>] [--total] [--json] [--limit N]
xfetch dev review lines --all [--language <list>] [--total] [--json] [--limit N]
```

Counts code, comment and blank lines per file. `<path>` may be a file or a
directory; a directory is scanned recursively with the same bounded walk as
`review doc --all`. `--all` scans every file under the current working
directory and cannot be combined with a path.

| Argument / option | Values | Default | Notes |
| --- | --- | --- | --- |
| `<path>` | file or directory | required unless `--all` | Relative to the layer request working directory |
| `--all` | flag | off | Count all files under the current directory |
| `--language <list>` | comma-separated keys | all | Also accepts `--language=<list>` and repetition; unknown keys are errors |
| `--total` | flag | off | Append aggregate `code`/`comments` totals to text output |
| `--limit N` | integer | `200` | Also accepts `--limit=N`; caps listed files and clamps to `500` |
| `--json` | flag | off | Print a JSON object |

Files up to 1 MiB are read while a shared 64 MiB budget lasts; binary files
(NUL byte in the first 4096 bytes) and invalid UTF-8 files are skipped.
Directories and `--all` reuse the bounded walk (50,000 files, depth 24, skipping
`.git`, `target`, `node_modules`, ...). Line classification comes from
`reviewers::count`: line and block comments are recognized outside strings,
blank lines inside a block comment count as comments, and a line with code
before or after a comment counts as code. Comment tokens are selected from the
file extension or special filename; unknown text files are counted with no
comment syntax. `--language` keeps only files whose detected language key is in
the list (for example `rust,python`), while scanned files without a recognized
language are skipped when a filter is active.

Text output prints one block per file, separated by a blank line, with the file
name and extension (the relative path for directory scans) as heading:

```text
src/lib.rs
code: 120
comments: 8

src/main.rs
code: 45
comments: 3
```

Files are sorted by path. JSON always includes the per-file array plus totals:

```json
{
  "scanned": 42,
  "count": 2,
  "code": 1234,
  "comments": 456,
  "blank": 120,
  "files": [
    { "path": "src/lib.rs", "code": 120, "comments": 8, "blank": 10 },
    { "path": "src/main.rs", "code": 45, "comments": 3, "blank": 4 }
  ]
}
```

`scanned` is the number of files returned by the walk before filters; `count`
is the number of entries listed after `--limit`; totals cover every counted
file. A single file is reported with its file name only. Errors exit `2`:
missing path and `--all` together, missing path without `--all`, non-existent
path, explicit file excluded by `--language`, unreadable/binary/oversized
explicit file, unknown option, invalid `--language` or invalid `--limit`.

`review lines` is also the source for the layer `post_render` hook: when the
layer is installed with `"hooks": ["post_render"]`, every fetch appends the
aggregate `code: <N>` and `comments: <N>` lines to the rendered output.

## `review manifest`

```text
xfetch dev review manifest [path] [--json]
```

Validates project manifests without executing package managers. Without a path
it checks `Cargo.toml` and `package.json` in the project root (at least one must
exist). `Cargo.toml` must be valid TOML and, when a `[package]` table exists,
contain `package.name` and a valid semver `package.version`. `package.json`
must be valid JSON with a string `name` and a valid semver `version`.

Text output prints one `[ok]`/`[bad]` line per manifest with its path and
version, followed by errors. JSON returns `valid` and a `manifests` array with
`path`, `kind`, `valid`, `version` and `errors`. Exit code is `2` when any
manifest is invalid.

## `review all`

```text
xfetch dev review all <path> [--json] [--line]
xfetch dev review --all <path> [--json] [--line]
```

Runs `review doc --all` and `review links --all` over the same path. Text lines
from both checks are prefixed with the document path, so links and validation
errors can be attributed directly. JSON groups the document report under
`documents` and the link report under `links`, with a top-level `valid` flag.
The command exits `2` if any document is invalid or any link is broken.

## `review shell`

```text
xfetch dev review shell <path>... [--shell bash|sh|zsh] [--shellcheck] [--json]
```

Syntax-checks shell scripts with `<shell> -n` or `shellcheck`. One or more paths are required;
each may be a file or a directory. `--shell` defaults to `bash`, also accepts
`sh` and `zsh`, and supports `--shell <value>` and `--shell=<value>`. The
interpreter must exist on `PATH`; unsupported or missing interpreters are
errors. `--shellcheck` requires `shellcheck` on `PATH` and runs it instead of
the interpreter syntax check; the JSON report shape is unchanged.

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
is read up to 256 KiB and fenced code blocks are ignored. The pure validation
lives in `reviewers::changelog`.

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
    { "version": "0.1.0", "date": "2026-12-15" }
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

Headings are lines whose trimmed start has one to six `#` characters (outside
YAML front matter and backtick or tilde fenced code blocks) followed by a
non-empty title. The scan and slugs come from `reviewers::formats::md::headings`,
shared with `review links`: lowercase ASCII alphanumerics, whitespace/`-`/`_`
collapsed to `-`, repeated headings suffixed `-1`, `-2`, ....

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

With `--check`, same-file anchor links (`#...`) extracted from the Markdown
(front matter, fenced code blocks and inline code are ignored) are compared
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
up to 4 MiB and must be valid UTF-8. The document is parsed as strict JSON while
the schema may be JSON or YAML; parse or access errors are reported as errors
(exit `2`, stderr). Instance validation is provided by the external `reviewers`
crate (`validate_instance`).

Supported schema keywords:

- `type`: a type name or an array of names; supported names are `object`,
  `array`, `string`, `number`, `integer`, `boolean`, `null` (unknown type
  names match anything);
- `required`, `properties`, `additionalProperties: false` for objects;
- `items` for arrays;
- `enum`, `const` for any value;
- `minLength`, `maxLength` measured in characters for strings;
- `minimum`, `maximum` for numbers;
- boolean schemas (`true` accepts any value, `false` rejects every value).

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
