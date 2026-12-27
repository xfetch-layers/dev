# tree feature

[Español](../../es/features/tree.md)

Displays the directory tree for the current project or a given path using the
external `dirrs` library. Read-only and offline.

## Command morphology

```text
xfetch dev tree [path] [--all] [--limit N] [--max-files N] [--max-depth N] [--hidden] [--dirs-only] [--no-ignore] [--size] [--metadata] [--stats] [--details] [--ext LIST] [--exclude-ext LIST] [--include GLOB] [--exclude GLOB] [--min-size SIZE] [--max-size SIZE] [--sort name|size|modified] [--dirs-first] [--follow-symlinks] [--root-label LABEL] [--no-root] [--size-format human|bytes] [--icons] [--glyphs|--no-glyphs|--ascii] [--json|--jsonl]
```

Value options accept either `--flag value` or `--flag=value`.

Arguments and options:

| Argument / option | Values | Default | Notes |
| --- | --- | --- | --- |
| `[path]` | directory | project root (`cwd`) | Relative to the layer request working directory |
| `--all`, `--unlimited` | flag | off | Full-tree mode: includes hidden entries, traverses ignored directories, enables Unicode connectors and icons; text output streams entries when none of `--json`, `--jsonl` or `--size` is set. Entry and depth limits remain unlimited by default; explicit limits are honored |
| `--limit <N>` | integer | all | Maximum entries; accepts `--limit=<N>`. Default is unlimited with no maximum clamp |
| `--max-files <N>` | integer | none | Maximum regular/followed files; directories and unfollowed symlinks are not counted |
| `--max-depth <N>` | integer | none | Maximum entry depth; top-level entries are depth `1`. Default is unlimited; an explicit value is honored even with `--all` |
| `--hidden`, `-a` | flag | off | Include hidden entries: dot-prefixed names and platform hidden flags (`UF_HIDDEN` on macOS, hidden attribute on Windows) |
| `--dirs-only`, `-d` | flag | off | List directories only, omitting files and unfollowed symlinks |
| `--no-ignore` | flag | off | Do not skip the default heavy directories (`.git`, `target`, `node_modules`, ...) |
| `--size` | flag | off | Show file sizes and recursive directory sizes in text and JSON; with `--details`, selects `Entry.size` for the inline size |
| `--metadata` | flag | off | Show portable metadata for the root and entries in text and JSON/JSONL |
| `--stats` | flag | off | Show file, directory, symlink and byte totals |
| `--details`, `-l`, `--info` | flag | off | Show inline kind, size, modified date (UTC) and `rw`/`ro` suffix; collects metadata for JSON/JSONL but does not print the metadata block unless `--metadata` is also given; does not enable `--size` |
| `--ext`, `--extension <LIST>` | list | none | Only files with these extensions; case-insensitive, leading dot optional, comma-separated and repeatable |
| `--exclude-ext <LIST>` | list | none | Omit files with these extensions; same list rules as `--ext` |
| `--include <GLOB>` | glob | none | Only non-directory entries matching this name pattern (`*`, `?`); repeatable |
| `--exclude <GLOB>` | glob | none | Omit matching entries; matching directories are pruned; repeatable |
| `--min-size <SIZE>` | size | none | Minimum size for regular/followed files (inclusive) |
| `--max-size <SIZE>` | size | none | Maximum size for regular/followed files (inclusive) |
| `--sort name\|size\|modified` | key | `name` | Sort order at every level; `mtime` is accepted as an alias for `modified` |
| `--dirs-first` | flag | off | Group directories before files at each level, preserving the selected sort inside each group |
| `--follow-symlinks` | flag | off | Follow symbolic links, classify them by target and report directory cycles in `errors` |
| `--root-label <LABEL>` | text | none | Replace the root line in text output; JSON still reports the resolved root in `path` |
| `--no-root` | flag | off | Omit the root line in text output; JSON is unchanged |
| `--size-format human\|bytes` | format | `human` | Text size formatting; `raw` is accepted as an alias for `bytes`; JSON sizes are always raw bytes |
| `--icons` | flag | off | Show Nerd Font icons in text and add `glyph`/`language` fields in JSON; requires glyph connectors |
| `--glyphs` | flag | on | Use Unicode box-drawing connectors |
| `--no-glyphs` | flag | off | Use ASCII connectors and disable icons, even if `--icons` or `--all` is set |
| `--ascii` | flag | off | Alias for `--no-glyphs` |
| `--json` | flag | off | Print a JSON object; mutually exclusive with `--jsonl` |
| `--jsonl`, `--ndjson` | flag | off | Print one compact JSON object per line (entry records plus a final summary record); streams via `dirrs::visit` unless `--size` is set; mutually exclusive with `--json` |
| `-h`, `--help` | flag | off | Print command help |

Running `xfetch dev tree` without a path scans the current project root.
Traversal is unlimited by default (no file-count or depth cap); `--limit`,
`--max-files` and `--max-depth` are explicit opt-in caps.

## Full-tree mode and streaming

`--all` (alias `--unlimited`) switches to the full-tree mode:

- Hidden entries are included.
- The default heavy-directory skip list is disabled.
- Entry and depth limits remain unlimited by default; an explicit `--limit`,
  `--max-files` or `--max-depth` is honored (values are never clamped).
- Unicode connectors and icons are enabled. An explicit `--no-glyphs`/`--ascii`
  still disables both the Unicode connectors and the icons.
- When none of `--json`, `--jsonl` or `--size` is set, text output streams
  entries through `dirrs::visit` instead of building an owned tree; `--details`
  works in this streaming path. The streaming path still applies filters,
  limits, sorting and symlink handling, and collects metadata lines plus summary
  stats and errors for the trailing blocks.
- With `--json`, or with `--size` in any output mode, the layer uses the full
  tree model from `dirrs::scan` (unlimited unless an explicit limit is given).
  `--jsonl` streams through `dirrs::visit` unless `--size` is set, in which
  case it uses that tree (see JSONL output). `--size` therefore still allows
  full traversal while computing recursive directory totals.

Icons are resolved per entry:

- Directories use a folder glyph.
- Unfollowed symbolic links use a link glyph.
- Files use the recognized language glyph from the project language helper
  (`project::languages::icon_for_path`); JSON also adds a `language` key with
  the language identifier.
- Other files use a generic file glyph.

Text icons use Nerd Font glyphs. Icons are disabled when ASCII connectors are
selected (`--no-glyphs` or `--ascii`), because icons require glyph connectors.
In JSON, icons add a `glyph` string to each entry and an optional `language`
string for recognized files.

## Traversal, filters and sorting

Common behavior:

- Paths resolve against the layer request working directory.
- `<path>` must exist and be a directory; a missing path, a file or an
  unreadable root exits `2`.
- Entries are sorted at every level according to `--sort`; the default is
  ascending file name.
- Hidden entries are skipped unless `--hidden` is given. An entry is hidden when
  its name starts with `.` or, through `dirrs`, when the platform marks it
  hidden (`UF_HIDDEN` on macOS and the filesystem hidden attribute on Windows).
- The heavy directories omitted by project walks are skipped by default:
  `.git`, `target`, `node_modules`, `.venv`, `venv`, `dist`, `build`, `.next`,
  `.cache`, `vendor`, `.tox`, `.mypy_cache`, `.pytest_cache` and
  `__pycache__`. `--no-ignore` disables this skip list without changing the
  other defaults; `--all` also disables it.
- Symbolic links are shown as `name -> target` and are not followed by default;
  their `kind` is `symlink` and they are omitted by `--dirs-only`.
  `--follow-symlinks` follows links to directories and files, classifies each
  link by its target (for example a link to a directory becomes `directory` and
  is descended into), and reports directory cycles as non-fatal errors with a
  message containing `cycle`. Broken links remain `symlink` entries.
- Unreadable child directories are treated as empty and recorded in `errors`; an
  unreadable root is an error.
- `--limit 0` lists no entries and marks the tree truncated when visible
  entries exist.
- `--max-depth` counts entry depth with top-level entries at depth `1`. Entries
  below the limit are omitted and `truncated_by` becomes `depth` when `dirrs`
  detects omitted descendants.
- `--max-files` counts regular files and followed file links. Once the limit is
  reached, traversal stops and `truncated_by` becomes `files`.
- `--limit` and `--max-files`/`--max-depth` errors are usage errors (exit `2`);
  non-integer values are rejected.
- Non-fatal traversal errors from `dirrs` scanning/streaming are always exposed
  in JSON and printed in a text `errors:` block when present.

Filters:

- Extensions are matched case-insensitively, a leading dot is optional, and
  `--ext`/`--extension` and `--exclude-ext` accept comma-separated lists and may
  be repeated. Empty items and surrounding whitespace are ignored.
- Name patterns use glob matching with `*` (any sequence) and `?` (one
  character), matched against the entry name. `--include` and `--exclude` are
  repeatable and take one pattern per value.
- `--include` applies to non-directory entries only; directories are still
  shown. `--exclude` omits matching files and links and prunes matching
  directories (their descendants are not visited).
- Size filters apply to regular/followed files only. Directories are still
  traversed and listed. Values are bytes or binary `K`/`M`/`G`/`T` suffixes
  (case-insensitive, with optional `B`/`iB` forms, for example `512`, `4K`,
  `10M`, `2G`, `1T`). Both bounds are inclusive. `--min-size` greater than
  `--max-size` is a usage error.

Sorting:

- `name` (default): ascending file name.
- `size`: descending size. Directories are ordered by their platform metadata
  size before any recursive total is computed; missing sizes compare as `0`;
  equal sizes fall back to name.
- `modified`: newest modification time first; equal times fall back to name.
- `--dirs-first` groups directories before files at every level while keeping
  the selected sort order inside each group. It also applies to streaming and
  text rendering.

## Text output

```text
/path/to/project
├── README.md
└── src
    ├── lib.rs
    └── main.rs
```

With `--ascii` or `--no-glyphs`:

```text
/path/to/project
|-- README.md
`-- src
    |-- lib.rs
    `-- main.rs
```

With `--root-label DEMO`, the first line is `DEMO` instead of the resolved root
path. With `--no-root`, the root line is omitted and the first entry starts at
column zero. With `--icons`, each entry is prefixed by its glyph and a space;
the glyphs are Nerd Font characters, so a Nerd Font is needed to render them.

With `--size`, files and directories append their size using binary units
(`B`, `KiB`, `MiB`, `GiB`, `TiB`) by default; directory sizes are recursive
totals of the listed files:

```text
/path/to/project
├── README.md  (2.2 KiB)
└── src  (12.4 KiB)
```

With `--size-format bytes`, sizes are printed as raw bytes:

```text
/path/to/project
├── README.md  (2300 B)
└── src  (12698 B)
```

When entries are omitted due to `--limit`, `--max-files` or `--max-depth`, a
final line is appended (the text marker does not name the truncation reason):

```text
... truncated at 300 entries
```

With `--metadata`, a metadata block is appended after the tree (root shown as
`.`; timestamps are Unix seconds or `null`):

```text
metadata:
  .: len=4096 readonly=false modified=1766000000 accessed=1766000000 created=null
  README.md: len=2300 readonly=false modified=1766000000 accessed=1766000000 created=null
```

With `--stats`, a summary line is appended:

```text
stats: 12 file(s), 3 dir(s), 0 symlink(s), 42000 byte(s)
```

The byte part is only printed when sizes are available (for example with
`--size`); otherwise the line ends after the symlink count.

If the scan collected non-fatal child errors, a text `errors:` block lists
`<path>: <message>` lines.

After the tree (and its truncation marker when present), optional blocks are
appended in this order: `--stats`, then `--metadata`, then `errors:`. The
streaming `--all` path collects metadata lines during the walk and uses the
summary stats and errors, but emits the same blocks in the same order.

## Entry details (`--details`)

`--details` (aliases `-l` and `--info`) annotates each text entry and collects
portable metadata for the root and every entry:

- In text output, after any `-> target` suffix, each entry line appends
  `  (kind, size, modified-UTC, rw|ro)`, for example:

  ```text
  main.rs  (file, 13 B, 2026-12-27 14:10:00Z, rw)
  ```

  `kind` is `directory`, `file` or `symlink`; `size` uses `--size-format`
  (`human` default or `bytes`); `modified` is UTC `YYYY-MM-DD HH:MM:SSZ`; `rw`
  means writable and `ro` means read-only. Unavailable fields print `-`.
- `--details` collects `metadata` for entries and the root, so `--json` and
  `--jsonl` include the same `metadata` objects as `--metadata`. It does not
  append the trailing text `metadata:` block unless `--metadata` is also given.
- `--details` does not enable `--size` or recursive sizes. With `--size`
  active, the inline size uses `Entry.size` (recursive directory totals and file
  sizes from the full tree). Otherwise it uses `Metadata.len` (platform metadata
  length for directories, file byte size for files, and symlink metadata when
  the link is not followed). Thus `--details --size` shows recursive directory
  sizes, while `--all --details` without `--size` streams and shows platform
  metadata lengths.
- `--details` works with and without `--all`. With `--all`, text output still
  streams through `dirrs::visit` when `--json`, `--jsonl` and `--size` are not
  set.
- In JSON output, `--details` adds `metadata` (the same schema as `--metadata`);
  the `size` field is still controlled by `--size`.

## JSON output

```json
{
  "path": "/path/to/project",
  "entries": 3,
  "truncated": false,
  "truncated_by": null,
  "tree": [
    { "name": "README.md", "path": "README.md", "kind": "file" },
    {
      "name": "src",
      "path": "src",
      "kind": "directory",
      "children": [
        { "name": "lib.rs", "path": "src/lib.rs", "kind": "file" }
      ]
    }
  ],
  "errors": []
}
```

- `path` is the resolved root path.
- `entries` is the number of listed entries (root excluded).
- `truncated` is true when visible entries were omitted by an entry, file or
  depth limit.
- `truncated_by` is the first limit that caused truncation: `"entries"`,
  `"files"`, `"depth"` or `null`.
- `tree` contains top-level entries; directory entries always carry a
  `children` array.
- `kind` is `file`, `directory` or `symlink`.
- Entry `path` is relative to the root using `/` separators.
- With `--size`, file and directory entries include `size` in bytes; directory
  sizes are recursive totals of the listed files. JSON sizes are always raw
  bytes, regardless of `--size-format`.
- Entries reached through a symbolic link include `target` when the link target
  can be read; this also applies to followed links.
- With `--icons` (and glyph connectors), each entry includes a `glyph` string;
  recognized language files also include `language`.
- `errors` lists non-fatal traversal errors as `{ path, kind, message }`; `kind`
  is the debug name of the underlying I/O error kind (for example
  `PermissionDenied` or `Other`).
- With `--stats`, top-level `stats` contains `files`, `directories`,
  `symlinks` and `bytes` (`null` when sizes are unavailable; enable `--size` to
  collect them).
- With `--metadata` or `--details`, top-level `metadata` describes the root and
  each entry has `metadata` with `len`, `readonly`, `modified`, `accessed` and
  `created` (timestamps are Unix seconds or `null`). `--details` adds these
  objects without printing the text metadata block; `metadata.len` is the raw
  platform metadata length, while entry `size` remains controlled by `--size`.

`--json` uses the full tree model; traversal is unlimited by default unless an
explicit limit option is given, and with `--all` it includes hidden and
normally-ignored entries. `--json` cannot be combined with `--jsonl` (usage
error, exit `2`).
`--root-label`, `--no-root` and `--size-format` affect text output only.

## JSONL output

`--jsonl` (alias `--ndjson`) prints one compact JSON object per line. It is
mutually exclusive with `--json`; combining them is a usage error (exit `2`).
Entry lines are followed by a final summary line. For example, with `--size`,
`--metadata` and `--stats`:

```json
{"record":"entry","name":"README.md","path":"README.md","kind":"file","depth":1,"size":2300,"metadata":{"len":2300,"readonly":false,"modified":1766000000,"accessed":1766000000,"created":null}}
{"record":"summary","path":"/path/to/project","entries":1,"truncated":false,"truncated_by":null,"errors":[],"stats":{"files":1,"directories":0,"symlinks":0,"bytes":2300},"metadata":{"len":4096,"readonly":false,"modified":1766000000,"accessed":1766000000,"created":null}}
```

- Entry records have `"record":"entry"`, `name`, `path` (root-relative), `kind`,
  `depth` (top-level `1`), plus optional `size` when sizes are collected
  (`--size`), `metadata` when metadata is collected (`--metadata` or
  `--details`), `target` for symlinks, and `glyph` plus optional `language` when
  icons are enabled (`--icons`/`--all` and glyph connectors). `size` and
  `metadata.len` are raw bytes; `metadata` uses the same schema as JSON.
- The final line is `"record":"summary"` with `path` (resolved root), `entries`,
  `truncated`, `truncated_by` and `errors`, plus optional `stats` when `--stats`
  is set and optional root `metadata` when metadata is collected. `errors`
  entries are `{ path, kind, message }`; `stats` is `{ files, directories,
  symlinks, bytes }` with `bytes` `null` unless sizes are available.
- With `--all` and without `--size`, JSONL streams entries through
  `dirrs::visit` (no full tree). With `--size` (including `--size --jsonl` with
  or without `--all`), it uses the full `dirrs::scan` tree so recursive
  directory totals can be included in entry `size`. Without `--all`, JSONL also
  streams unless `--size` is set.
- Filtering, sorting, limits, symlink following/cycle reporting, skip
  directories, non-fatal errors and exit codes are shared with the normal tree
  path; limits are unlimited by default and explicit limits are honored, while
  `--all` still disables the heavy-directory skip list.
- `--root-label`, `--no-root`, `--size-format` and connector style
  (`--glyphs`/`--no-glyphs`/`--ascii`) affect text output only; JSON/JSONL
  values are raw bytes and structured strings. `--no-glyphs`/`--ascii` also
  disables icons, so JSONL includes `glyph`/`language` only when icons are
  enabled.

## Errors and exit codes

Exit code is `0` for a successful scan or `--help`. Validation errors exit `2`:

- unknown flags;
- missing values for value options;
- invalid `--limit`, `--max-files`, `--max-depth`, `--sort`, `--size-format`,
  `--min-size` or `--max-size` values (including non-integers, unknown suffixes
  and overflow);
- `--min-size` greater than `--max-size`;
- `--json` combined with `--jsonl` (`--json and --jsonl cannot be combined`);
- two paths;
- a missing, non-directory or unreadable root.

Non-fatal child errors do not change the exit code; they are reported in JSON
`errors` and in the text `errors:` block. `--limit` values are not clamped; any
valid non-negative integer is accepted.

## Implementation note

The scan, streaming visitor, tree model, metadata, stats and base text renderer
come from `dirrs` (`scan`, `visit`, `Tree`, `Entry`, `Metadata`, `Stats`,
`render_text_with`, `format_size`); the layer owns argument parsing, path
resolution, filter and option mapping, streaming/icon/details text presentation,
and JSON and JSONL rendering. Icon lookup delegates to the project language
classifier. `reviewers` remains a pure in-memory text library with no filesystem
access and is unchanged; filesystem metadata and scanning stay in `dirrs`.

## Related documents

- [Overview](../01-overview.md)
- [Usage](../02-usage.md)
- [Feature contracts](../03-feature-contracts.md)
- [Layer structure](../structure.md)
- [tree in Spanish](../../es/features/tree.md)
