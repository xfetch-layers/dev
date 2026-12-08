# xfetch dev layer

[![CI](https://github.com/xfetch-layers/dev/actions/workflows/ci.yml/badge.svg?branch=dev&event=push)](https://github.com/xfetch-layers/dev/actions/workflows/ci.yml)
[![License: GPL-3.0-only](https://img.shields.io/badge/license-GPL--3.0--only-blue.svg)](https://www.gnu.org/licenses/gpl-3.0.html)

One installable developer toolkit for xfetch.

This repository is a single layer. Install it once and use its features through
`xfetch dev <feature>` subcommands.

```bash
xfetch layer install dev
xfetch dev git
xfetch dev project
xfetch dev tools
xfetch dev review doc README.md --format markdown
```

## Features

| Command | Documentation | Description |
| --- | --- | --- |
| `xfetch dev git` (`--json`, `--short`) | [git](src/features/git/README.md) | Repository, branch, commit, status and upstream context |
| `xfetch dev project [--json]` | [project](src/features/project/README.md) | Project markers, languages and package managers |
| `xfetch dev tools [--json]` | [tools](src/features/tools/README.md) | Installed tool versions |
| `xfetch dev review doc <path> [--format ...]` | [review](src/features/review/README.md) | Validate JSON, JSONC, TOML and Markdown documents |

Each feature owns its help:

```bash
xfetch dev git --help
xfetch dev review doc --help
```

## Related documents

- [Documentation index](docs/README.md)
- [Layer structure (English)](docs/en/structure.md)
- [Estructura de la capa (Español)](docs/es/estructura.md)
- [git feature](src/features/git/README.md)
- [project feature](src/features/project/README.md)
- [tools feature](src/features/tools/README.md)
- [review feature](src/features/review/README.md)

The structure documents cover the repository layout, adding a feature, the
feature contract, catalog generation, local validation and releases.
