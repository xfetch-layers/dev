# summary feature

[Español](../../es/features/summary.md)

One-shot overview of the current project and key installed tools.

## Command morphology

```text
xfetch dev summary [--lines] [--json]
```

Options:

| Option | Description |
| --- | --- |
| `--lines` | Include aggregate `code`, `comments` and `blank` line counts |
| `--json` | Print one JSON object with `project`, `tools` and optional `lines` |
| `-h`, `--help` | Print command help |

Unknown arguments exit `2`. The project root is the layer request working
directory.

## Behavior

- Reuses the same read-only project detection as `project` / `project detect`:
  project name, canonical root, marker files, languages and package managers.
- Reports versions of `rustc`, `cargo`, `node`, `python3`, `go` and `docker`
  from the same collector used by `tools versions`.
- Missing tools are rendered as `not found` in text output and `null` in JSON.
- With `--lines`, walks the project root with the same project walk as
  `review lines` (no file-count or depth cap) and adds aggregate line counts to
  text and JSON output.
- Git state is not included; use the separate `git` layer (`xfetch git ...`).
- Read-only and offline; it does not write files or install tools.

Text output:

```text
project: my-app
root: /path/to/my-app
languages: Rust
managers: cargo
markers: .git, Cargo.toml

tools:
  rustc: rustc 1.97.0 (...)
  cargo: cargo 1.97.0
  node: not found
  python3: Python 3.14.0
  go: go version go1.26.0 linux/amd64
  docker: Docker version 28.0.0, build abcdef
```

JSON output:

```json
{
  "project": {
    "project": "my-app",
    "root": "/path/to/my-app",
    "languages": ["Rust"],
    "managers": ["cargo"],
    "markers": [".git", "Cargo.toml"]
  },
  "tools": {
    "rustc": "rustc 1.97.0 (...)",
    "cargo": "cargo 1.97.0",
    "node": null,
    "python3": "Python 3.14.0",
    "go": "go version go1.26.0 linux/amd64",
    "docker": "Docker version 28.0.0, build abcdef"
  }
}
```

With `--lines`, text appends `lines: code N, comments N, blank N` and JSON adds
`"lines": { "code": N, "comments": N, "blank": N }`.

Exit code is `0` unless usage arguments are invalid.

## Related documents

- [Overview](../01-overview.md)
- [Usage](../02-usage.md)
- [Feature contracts](../03-feature-contracts.md)
- [Layer structure](../structure.md)
- [summary in Spanish](../../es/features/summary.md)
