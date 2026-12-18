# Dev layer overview

`xfetch-layers/dev` is one installable native xfetch layer that packages a
developer workflow toolkit. It is installed once and exposes several features
under the `dev` command:

```bash
xfetch layer install dev
xfetch dev summary
xfetch dev project doctor
xfetch dev review doc README.md
xfetch dev review imports src
xfetch dev tree src
xfetch dev release check
```

## Features

| Feature | Command | Purpose |
| --- | --- | --- |
| `project` | `xfetch dev project` | Project detection, health checks, hygiene and ecosystem facts |
| `tools` | `xfetch dev tools` | Installed tools, environment facts and toolchain pins |
| `review` | `xfetch dev review` | Validate documents, links, hygiene, imports, shell scripts, changelogs and JSON schemas |
| `release` | `xfetch dev release` | Release preflight and version consistency |
| `summary` | `xfetch dev summary` | Project and tool overview in one call |
| `check` | `xfetch dev check` | Detect and optionally run formatters, linters and tests |
| `tree` | `xfetch dev tree` | Display a directory tree with Unicode or ASCII connectors |

The features are modules inside the same layer crate. They are not independent
layers and do not have independent catalog entries; updating one releases the
same `dev` layer with a new version.

## Requirements

- xfetch 1.0.5 or newer.
- A native `xfetch-layer-dev` binary installed under
  `~/.config/xfetch/layers/` (or discovered through `XFETCH_LAYER_DEV_DIR` or
  `PATH`).
- Local development tools only. The layer is read-only and offline; it does not
  install tools, modify the project or print secrets.

## Quick start

```bash
# Install from the routed catalog
xfetch layer install dev

# Inspect the current project
xfetch dev project
xfetch dev project doctor
xfetch dev review lines
xfetch dev tree src

# Review and release checks
xfetch dev review doc README.md --format md
xfetch dev release check

# Run the detected formatters, linters and tests
xfetch dev check --run
```

Every feature owns its own help:

```bash
xfetch dev --help
xfetch dev project --help
xfetch dev review doc --help
```

## Scope and boundaries

- `dev` analyzes the current project and local tools. It does not inspect Git
  state; that belongs to the separate `git` layer (`xfetch git ...`).
- It does not collect security inventories, sign reports, hash files or expose
  secrets; those belong to the `security` layer.
- All commands are read-only and offline unless a command explicitly says
  otherwise. Output is written to stdout and diagnostics to stderr.
- When enabled in the xfetch `layers` configuration, the `post_render` hook
  appends the `review lines` summary (`code: N` and `comments: N`) to every
  fetch.
- Commands that validate input return exit code `2` when the input is invalid.

## Documentation map

- [Usage](02-usage.md)
- [Feature contracts](03-feature-contracts.md)
- [Development](04-development.md)
- [Testing](05-testing.md)
- [Release](06-release.md)
- [Troubleshooting](07-troubleshooting.md)
- [Layer structure](structure.md)
- Feature references: [project](features/project.md),
  [tools](features/tools.md), [review](features/review.md),
  [release](features/release.md), [summary](features/summary.md),
  [check](features/check.md), [tree](features/tree.md)
