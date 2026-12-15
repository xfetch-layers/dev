# xfetch dev layer

[![CI](https://github.com/xfetch-layers/dev/actions/workflows/ci.yml/badge.svg?branch=dev&event=push)](https://github.com/xfetch-layers/dev/actions/workflows/ci.yml)
[![License: GPL-3.0-only](https://img.shields.io/badge/license-GPL--3.0--only-blue.svg)](https://www.gnu.org/licenses/gpl-3.0.html)

Developer workflow toolkit for xfetch, packaged as one installable layer.

Git state lives in the separate `git` layer from
[`xfetch-layers/git`](https://github.com/xfetch-layers/git): install it
with `xfetch layer install git --repo https://github.com/xfetch-layers/git.git` and use `xfetch git ...`.

```bash
xfetch layer install dev
xfetch dev summary
xfetch dev summary --json
xfetch dev project doctor
xfetch dev review doc README.md --format markdown
xfetch dev release check
```

## Features

| Command | Documentation | Description |
| --- | --- | --- |
| `xfetch dev project [command] [--json]` | [project](docs/en/features/project.md) | Detection, health checks, hygiene and ecosystem facts |
| `xfetch dev tools [command] [--json]` | [tools](docs/en/features/tools.md) | Tool versions, environment and toolchain pins |
| `xfetch dev review [command] [--json]` | [review](docs/en/features/review.md) | Validate docs, links, shell, changelogs and schemas |
| `xfetch dev release [check\|semver]` | [release](docs/en/features/release.md) | Release preflight and version consistency |
| `xfetch dev summary [--json]` | [summary](docs/en/features/summary.md) | Project and tool overview in one call |
| `xfetch dev check [--run]` | [check](docs/en/features/check.md) | Detect and run formatters, linters and tests |

Each feature owns its help:

```bash
xfetch dev project --help
xfetch dev review --help
```

## Documentation

- [Documentation index](docs/README.md)
- [Layer structure (English)](docs/en/structure.md)
- [Estructura de la capa (Español)](docs/es/estructura.md)
- Feature references (English): [project](docs/en/features/project.md), [tools](docs/en/features/tools.md), [review](docs/en/features/review.md), [release](docs/en/features/release.md), [summary](docs/en/features/summary.md), [check](docs/en/features/check.md)
- Referencias de features (Español): [project](docs/es/features/project.md), [tools](docs/es/features/tools.md), [review](docs/es/features/review.md), [release](docs/es/features/release.md), [summary](docs/es/features/summary.md), [check](docs/es/features/check.md)
