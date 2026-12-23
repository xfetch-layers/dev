# tree feature

[Español](../../es/features/tree.md)

Displays the directory tree for the current project or a given path using the
external `dirrs` library. Read-only and offline.

## Command morphology

```text
xfetch dev tree [path] [--limit N] [--hidden] [--dirs-only] [--size] [--metadata] [--stats] [--glyphs|--no-glyphs|--ascii] [--json]
```

Arguments and options:

| Argument / option | Values | Default | Notes |
| --- | --- | --- | --- |
| `[path]` | directory | project root (`cwd`) | Relative to the layer request working directory |
| `--limit <N>` | integer | `500` | Also accepts `--limit=<N>`; values greater than `1000` are clamped to `1000` |
| `--hidden`, `-a` | flag | off | Include hidden entries: dot-prefixed names and platform hidden flags (`UF_HIDDEN` on macOS, hidden attribute on Windows) |
| `--dirs-only`, `-d` | flag | off | List directories only |
| `--size` | flag | off | Show file sizes and recursive directory sizes in text and JSON |
| `--metadata` | flag | off | Show portable metadata for the root and entries in text and JSON |
| `--stats` | flag | off | Show file, directory, symlink and byte totals |
| `--glyphs` | flag | on | Use Unicode box-drawing connectors |
| `--no-glyphs` | flag | off | Use ASCII connectors |
| `--ascii` | flag | off | Alias for `--no-glyphs` |
| `--json` | flag | off | Print a JSON object |
| `-h`, `--help` | flag | off | Print command help |

Running `xfetch dev tree` without a path scans the current project root. There
is no depth flag: the whole directory or path is traversed recursively, bounded
by `--limit` and an internal safety depth of 64 levels.

Common behavior:

- Paths resolve against the layer request working directory.
- `<path>` must exist and be a directory; a missing path or a file exits `2`.
- Entries are sorted by file name at every level.
- Hidden entries are skipped unless `--hidden` is given. An entry is hidden when
  its name starts with `.` or, through `dirrs`, when the platform marks it
  hidden (`UF_HIDDEN` on macOS and the filesystem hidden attribute on Windows).
- The heavy directories omitted by project walks are always skipped:
  `.git`, `target`, `node_modules`, `.venv`, `venv`, `dist`, `build`, `.next`,
  `.cache`, `vendor`, `.tox`, `.mypy_cache`, `.pytest_cache` and
  `__pycache__`.
- Symbolic links are shown as `name -> target` and never followed;
  `--dirs-only` omits them.
- Unreadable child directories are treated as empty; an unreadable root is an
  error.
- `--limit 0` lists no children and marks the tree truncated when visible
  entries exist.
- `--metadata` exposes portable `dirrs::Metadata` (`len`, `readonly`, optional
  `modified`/`accessed`/`created` timestamps) for the root and entries.
- `--stats` exposes `dirrs::Stats` (`files`, `directories`, `symlinks`,
  optional `bytes`) computed from the listed entries.
- Non-fatal traversal errors from `dirrs::Tree::errors` are always exposed in
  JSON and printed in a text `errors:` block when present.
- The scan, metadata, tree model, stats and text rendering come from `dirrs`
  (`scan`, `Tree`, `Entry`, `Metadata`, `Stats`, `render_text`); the layer
  owns argument parsing, path resolution and JSON/text presentation.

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

With `--size`, files and directories append their size using binary units
(`B`, `KiB`, `MiB`, `GiB`, `TiB`); directory sizes are recursive totals of the
listed files:

```text
/path/to/project
├── README.md  (2.3 KiB)
└── src  (12.4 KiB)
```

When entries are omitted due to `--limit` or the safety depth, a final line is
appended:

```text
... truncated at 500 entries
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

If the scan collected non-fatal child errors, a text `errors:` block lists
`<path>: <message>` lines.

## JSON output

```json
{
  "path": "/path/to/project",
  "entries": 3,
  "truncated": false,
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
- `truncated` is true when visible entries were omitted by `--limit` or the
  safety depth.
- `tree` contains top-level entries; directory entries always carry a
  `children` array.
- `kind` is `file`, `directory` or `symlink`.
- Entry `path` is relative to the root using `/` separators.
- With `--size`, file and directory entries include `size` in bytes; directory
  sizes are recursive totals of the listed files.
- Symlink entries include `target` when the link target can be read.
- `errors` lists non-fatal traversal errors as `{ path, kind, message }`.
- With `--stats`, top-level `stats` contains `files`, `directories`,
  `symlinks` and `bytes` (`null` when sizes are unavailable).
- With `--metadata`, top-level `metadata` describes the root and each entry
  has `metadata` with `len`, `readonly`, `modified`, `accessed` and `created`
  (timestamps are Unix seconds or `null`).

Exit code is `0` for a successful scan and `2` for usage errors, invalid
`--limit`, missing paths, non-directory paths or unreadable roots.

## Related documents

- [Overview](../01-overview.md)
- [Usage](../02-usage.md)
- [Feature contracts](../03-feature-contracts.md)
- [Layer structure](../structure.md)
- [tree in Spanish](../../es/features/tree.md)
