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
| `project scripts` | List script files with a type glyph and their path |
| `project languages` | Files, bytes and lines per language with a glyph |
| `project frameworks` | Frameworks and tooling detected from manifests and configs |
| `project size` | Largest files and directories |
| `project container` | Docker, Compose and devcontainer detection |
| `project workspace` | Cargo workspace members and duplicate versions |
| `project deps` | Lockfile and manifest summary |
| `project ci` | Detected CI configuration |

All commands accept `--json`; `size` accepts `--limit`.

`scripts` lists script files (detected by extension or shebang) with a Nerd
Font glyph per type by default. Use `--no-glyphs` to hide the glyph, `--type`
to filter by type (for example `--type sh,ps1`) and `--limit` to cap entries.
An optional `[path]` selects the directory to scan; it defaults to the current
directory.

`languages` counts files, bytes and lines per language (detected by extension
or special filename) with a Nerd Font glyph per language by default. It accepts
`--no-glyphs`, `--limit`, `--primary` (only the predominant language) and the
same optional `[path]`.

`frameworks` detects frameworks and tooling from manifests (`package.json`,
`Cargo.toml`, `pyproject.toml`, `composer.json`, `requirements.txt`, `go.mod`,
`Gemfile`, `pom.xml`, `build.gradle`, `pubspec.yaml`, `mix.exs`, `*.csproj`,
`Package.swift`) and config filenames (`vite.config.*`, `next.config.*`,
`tailwind.config.*`, `manage.py`, `tauri.conf.json`, ...). It accepts
`--kind` (frontend, backend, mobile, desktop, ml, ui, build, testing),
`--primary`, `--no-glyphs`, `--limit` and the optional `[path]`.

## Examples

```bash
xfetch dev project
xfetch dev project doctor
xfetch dev project license --json
xfetch dev project todo
xfetch dev project scripts
xfetch dev project scripts site --type sh,ps1 --no-glyphs
xfetch dev project languages
xfetch dev project languages site --no-glyphs
xfetch dev project languages --primary
xfetch dev project frameworks
xfetch dev project frameworks --kind backend,testing --no-glyphs
xfetch dev project frameworks --primary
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
