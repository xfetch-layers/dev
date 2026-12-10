# project feature

Project detection, health checks and hygiene for the current project.

```bash
xfetch dev project [detect] [--json]
```

## Commands

| Command | Description |
| --- | --- |
| `project` / `project detect` | Markers, languages and package managers |
| `project doctor` | Aggregate project health checks |
| `project readme` | README structure check |
| `project license` | License detection and manifest consistency |
| `project editorconfig` | Validate `.editorconfig` |
| `project structure` | Expected files for the detected project type |
| `project gitignore` | Suggested `.gitignore` patterns |
| `project todo` | Scan TODO/FIXME/HACK/XXX markers |
| `project size` | Largest files and directories |
| `project container` | Docker, Compose and devcontainer detection |
| `project workspace` | Cargo workspace members and duplicate versions |
| `project deps` | Lockfile and manifest summary |
| `project ci` | Detected CI configuration |

All commands accept `--json`; `size` accepts `--limit`.

## Examples

```bash
xfetch dev project
xfetch dev project doctor
xfetch dev project license --json
xfetch dev project todo
xfetch dev project container
xfetch dev project workspace
xfetch dev project ci
```

## Behavior

- Detection is based on marker files such as `Cargo.toml`, `package.json`,
  `pyproject.toml`, `go.mod`, `CMakeLists.txt` and lockfiles.
- Reads are bounded and skip heavy or generated directories.
- It does not execute project tools, write files or use the network.

Run `xfetch dev project <command> --help` for exact options.
