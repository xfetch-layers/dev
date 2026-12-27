# xfetch dev layer

[![CI](https://github.com/xfetch-layers/dev/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/xfetch-layers/dev/actions/workflows/ci.yml)
[![Security](https://github.com/xfetch-layers/dev/actions/workflows/security.yml/badge.svg?branch=main)](https://github.com/xfetch-layers/dev/actions/workflows/security.yml)
[![Release](https://img.shields.io/github/v/release/xfetch-layers/dev)](https://github.com/xfetch-layers/dev/releases)
[![MSRV](https://img.shields.io/badge/MSRV-1.97.0-blue.svg)](https://www.rust-lang.org)
[![License: GPL-3.0-only](https://img.shields.io/badge/license-GPL--3.0--only-blue.svg)](https://www.gnu.org/licenses/gpl-3.0.html)

Developer workflow toolkit for xfetch, packaged as one installable layer.

Git state lives in the separate `git` layer from
[`xfetch-layers/git`](https://github.com/xfetch-layers/git): install it
with `xfetch layer install git --repo https://github.com/xfetch-layers/git.git` and use `xfetch git ...`.

```bash
xfetch layer install dev
xfetch dev summary
xfetch dev summary --json
xfetch dev summary --lines
xfetch dev project doctor
xfetch dev review lines src --language rust
xfetch dev review imports src --json
xfetch dev review hygiene src --max-line 100
xfetch dev project env
xfetch dev tree src
xfetch dev review manifest
xfetch dev review doc README.md --format md
xfetch dev release check
xfetch dev release notes
```

## Features

| Command | Documentation | Description |
| --- | --- | --- |
| `xfetch dev project [command] [--json]` | [project](docs/en/features/project.md) | Detection, health checks, hygiene and ecosystem facts |
| `xfetch dev tools [command] [--json]` | [tools](docs/en/features/tools.md) | Tool versions, PATH lookup, environment and toolchain pins |
| `xfetch dev review [command] [--json]` | [review](docs/en/features/review.md) | Validate docs, links, hygiene, imports, manifests, shell, changelogs and schemas |
| `xfetch dev release [check\|semver\|notes]` | [release](docs/en/features/release.md) | Release preflight, version checks and changelog notes |
| `xfetch dev summary [--lines] [--json]` | [summary](docs/en/features/summary.md) | Project, tool and optional line-count overview in one call |
| `xfetch dev check [--run]` | [check](docs/en/features/check.md) | Detect and run formatters, linters and tests |
| `xfetch dev tree [path] [options]` | [tree](docs/en/features/tree.md) | Directory tree with Unicode/ASCII connectors, filters, sizes, details, icons, unlimited mode and JSON/JSONL |

Enable the `post_render` hook to append the `review lines` summary
(`code: N` and `comments: N`) to every fetch:

```json
"layers": [
    { "layer": "dev", "hooks": ["post_render"] }
]
```

Each feature owns its help:

```bash
xfetch dev project --help
xfetch dev review --help
```

## Documentation

- [Documentation index](docs/README.md)
- [Layer structure (English)](docs/en/structure.md)
- [Estructura de la capa (Español)](docs/es/estructura.md)
- Feature references (English): [project](docs/en/features/project.md), [tools](docs/en/features/tools.md), [review](docs/en/features/review.md), [release](docs/en/features/release.md), [summary](docs/en/features/summary.md), [check](docs/en/features/check.md), [tree](docs/en/features/tree.md)
- Referencias de features (Español): [project](docs/es/features/project.md), [tools](docs/es/features/tools.md), [review](docs/es/features/review.md), [release](docs/es/features/release.md), [summary](docs/es/features/summary.md), [check](docs/es/features/check.md), [tree](docs/es/features/tree.md)
