# project feature

[Español](../../es/features/project.md)

Project detection, health checks, hygiene, project inventories and ecosystem
facts for the current project. Every command is read-only and offline.

## Command morphology

```text
xfetch dev project [detect|project] [--json]
xfetch dev project doctor [--json]
xfetch dev project readme [--json]
xfetch dev project license [--json]
xfetch dev project editorconfig [--json]
xfetch dev project structure [--json]
xfetch dev project gitignore [--json]
xfetch dev project env [--json]
xfetch dev project todo [--limit N] [--json]
xfetch dev project scripts [path] [--json] [--type <list>] [--limit N] [--glyphs|--no-glyphs]
xfetch dev project languages [path] [--primary] [--json] [--limit N] [--glyphs|--no-glyphs]
xfetch dev project frameworks [path] [--primary] [--kind <list>] [--limit N] [--glyphs|--no-glyphs] [--json]
xfetch dev project size [--limit N] [--json]
xfetch dev project container [--json]
xfetch dev project ports [--json]
xfetch dev project workspace [--json]
xfetch dev project deps [--json]
xfetch dev project ci [--json]
```

`xfetch dev project` without a subcommand is an alias of
`xfetch dev project detect`. `project project` is also accepted as an alias of
`detect`. When the first argument starts with `-`, it is forwarded to `detect`,
so `xfetch dev project --json` works.

Help forms:

- `xfetch dev project --help` (or `-h`, `help`) prints the feature help.
- `xfetch dev project <command> --help` prints the command help.

Every subcommand accepts `-h`/`--help` and `--json`; only the commands listed
above accept additional options.

## Common behavior

- The project root is the layer request working directory (`cwd`).
- Relative paths are resolved against that working directory.
- Read-only and offline: no project command installs tools, writes files or
  uses the network.
- Project walks have no file-count or depth cap, ignore symlinks and skip
  `.git`, `target`, `node_modules`, `.venv`, `venv`, `dist`, `build`, `.next`,
  `.cache`, `vendor`, `.tox`, `.mypy_cache`, `.pytest_cache` and
  `__pycache__`. `scripts`, `languages`, `frameworks`, `todo` and `size` accept
  `--limit N` to cap listed results; without it they are unlimited.
- Results go to stdout; diagnostics go to stderr.
- Exit code `0` means success; `2` means invalid usage or a validation
  failure. `readme`, `license`, `editorconfig` and `structure` return `2` when
  their validation fails; `workspace` returns `2` for malformed root workspace
  manifests and `ports` returns `2` only for usage errors.

## `project` / `project detect`

```text
xfetch dev project [detect] [--json]
```

Reports the project name, canonical root, marker files, detected languages and
package managers.

Markers: `.git`, `Cargo.toml`, `package.json`, `pyproject.toml`, `go.mod`,
`pom.xml`, `build.gradle`, `build.gradle.kts`, `CMakeLists.txt`, `Makefile`,
`Dockerfile`, `docker-compose.yml`, `docker-compose.yaml`, `compose.yml`,
`compose.yaml`.

Language markers: `Cargo.toml` (Rust), `package.json`
(JavaScript/TypeScript), `tsconfig.json` (TypeScript), `pyproject.toml`,
`requirements.txt`, `setup.py` (Python), `go.mod` (Go), `pom.xml` (Java),
`build.gradle` (Java/Kotlin), `build.gradle.kts` (Kotlin), `CMakeLists.txt`,
`Makefile` (C/C++), `Gemfile` (Ruby), `composer.json` (PHP), `mix.exs`
(Elixir).

Manager markers: `Cargo.lock` (cargo), `package-lock.json` (npm),
`pnpm-lock.yaml` (pnpm), `yarn.lock` (yarn), `bun.lockb`/`bun.lock` (bun),
`poetry.lock` (poetry), `uv.lock` (uv), `Pipfile.lock` (pipenv),
`requirements.txt` (pip), `go.mod` (go modules), `Gemfile.lock` (bundler),
`composer.lock` (composer). Values are deduplicated and sorted.

Text output:

```text
project: my-app
root: /path/to/my-app
languages: Rust
managers: cargo
markers: .git, Cargo.toml
```

JSON output:

```json
{
  "project": "my-app",
  "root": "/path/to/my-app",
  "languages": ["Rust"],
  "managers": ["cargo"],
  "markers": [".git", "Cargo.toml"]
}
```

Empty lists render as `none` in text output. Missing markers produce a minimal
report with exit code `0`, not an error.

## `project doctor`

```text
xfetch dev project doctor [--json]
```

Aggregates health checks into one report:

| Check | Pass condition |
| --- | --- |
| `readme` | A README file exists at the root (`readme*` with no extension or `.md`, `.markdown`, `.rst`, `.txt`) |
| `license` | A root file starts with `LICENSE`, `LICENCE` or `COPYING` |
| `gitignore` | `.gitignore` is a file |
| `editorconfig` | `.editorconfig` is a file |
| `ci` | At least one CI configuration file is detected |
| `lockfile` | At least one known lockfile exists |

It also reads toolchain pins (see `tools toolchain`) and compares them with
installed tools. `warnings` counts failed checks plus mismatched or missing
pinned toolchains. Git repository inspection is not part of `dev`; use the
`git` layer (`xfetch git status`).

Text output starts with `project:`, `root:` and `warnings:`, followed by
`[ok]`/`[warn]` lines and an optional `toolchain:` block.

JSON output:

```json
{
  "project": "my-app",
  "root": "/path/to/my-app",
  "languages": ["Rust"],
  "managers": ["cargo"],
  "warnings": 1,
  "checks": [
    { "check": "readme", "status": "ok", "detail": "README.md" }
  ],
  "toolchain": [
    {
      "tool": "rust",
      "expected": "1.97.0",
      "source": "rust-toolchain.toml",
      "installed": "rustc 1.97.0",
      "matches": true
    }
  ]
}
```

`checks` entries always use `status: "ok"` or `"warn"`. The command exits `0`
even when warnings are reported.

## `project readme`

```text
xfetch dev project readme [--json]
```

Reads the root README (first sorted match named `readme*` with extension `md`,
`markdown`, `rst`, `txt` or no extension) up to 256 KiB and checks:

- required: `title` (starts with `#`), `install`, `usage`
  (`usage`, `getting started` or `quick start`), `license`;
- optional: `contributing`, `tests`, `badges`.

The command is valid only when all required checks pass. If no README exists,
it reports `valid: false` with `errors: ["no README file found"]` and exits
`2`.

JSON output (README found):

```json
{
  "path": "/path/to/README.md",
  "valid": true,
  "checks": {
    "title": true,
    "install": true,
    "usage": true,
    "license": true,
    "contributing": false,
    "tests": false,
    "badges": false
  }
}
```

Text output prints the README path and one `[ok]`/`[warn]` line per check.
Exit code is `2` when `valid` is false.

## `project license`

```text
xfetch dev project license [--json]
```

Finds the license file at the root (`LICENSE*`, `LICENCE*` or `COPYING*`),
reads up to 16 KiB and detects: `AGPL`, `LGPL`, `GPL`, `Apache-2.0`, `MPL-2.0`,
`MIT`, `BSD`, `ISC`, `Unlicense`.

It then reads the manifest license from `Cargo.toml` (`package.license`) or,
if absent, `package.json` (`license`). The result is inconsistent only when
both a detected license and a manifest license exist and the first manifest
token (length greater than two) is not found in the detected license name.

JSON output:

```json
{
  "license_file": "/path/to/LICENSE",
  "detected": "GPL",
  "manifest": "GPL-3.0-only",
  "consistent": true,
  "valid": true
}
```

`license_file`, `detected` and `manifest` can be `null`. Missing files are not
errors by themselves; the command exits `2` only when both values exist and are
inconsistent. Text output prints `license file:`, `detected:`, `manifest:` and
`consistent: yes|no`.

## `project editorconfig`

```text
xfetch dev project editorconfig [--json]
```

If `.editorconfig` is absent, the command returns valid with exit code `0` and
`note: "no .editorconfig"`. Otherwise it reads up to 256 KiB and validates
(through `reviewers::editorconfig::validate`):

- the file starts with `root = true` before any section;
- section headers use `[name]` with a non-empty name;
- properties use `key = value` inside a section;
- known values: `indent_style` (`tab`, `space`), `end_of_line` (`lf`, `crlf`,
  `cr`), `charset` (`utf-8`, `utf-8-bom`, `latin1`, `utf-16be`, `utf-16le`),
  `trim_trailing_whitespace` and `insert_final_newline` (`true`, `false`),
  `indent_size`, `max_line_length` and `tab_width` (number or `tab`).

Comments start with `#` or `;`. Errors include line numbers where applicable.

JSON output:

```json
{
  "path": "/path/to/.editorconfig",
  "valid": false,
  "sections": 2,
  "errors": ["line 4: indent_style must be tab or space"]
}
```

Text output: `ok: <path> (N section(s))` or `invalid: <path>` followed by one
`- <error>` line per problem. Exit code is `2` when invalid.

## `project structure`

```text
xfetch dev project structure [--json]
```

Checks expected files for the detected project type:

- Always: `README`, `LICENSE`, `.gitignore`.
- Rust: `Cargo.toml`, `src/{main,lib}.rs`.
- JavaScript/TypeScript or TypeScript: `package.json`,
  `src/` or `index.{js,ts}`.
- Python: `pyproject.toml / requirements.txt`.
- Go: `go.mod`, `main.go` or `cmd/`.

Each entry is a named path with a boolean `present`. Missing entries are
listed in `missing`.

JSON output:

```json
{
  "languages": ["Rust"],
  "checks": [
    { "path": "README", "present": true },
    { "path": "Cargo.toml", "present": true }
  ],
  "missing": [],
  "complete": true
}
```

Text output prints `[ok] <path>` or `[missing] <path>` per check. Exit code is
`0` when `complete` is true, otherwise `2`.

## `project gitignore`

```text
xfetch dev project gitignore [--json]
```

Reads the root `.gitignore` (empty if missing) and suggests patterns for the
detected languages:

| Ecosystem | Suggested patterns |
| --- | --- |
| `macOS` | `.DS_Store` |
| `generic` | `*.log` |
| `Rust` | `/target` |
| `Node` | `node_modules`, `.env` |
| `Python` | `__pycache__`, `.venv`, `*.pyc` |
| `JVM` | `build/`, `.gradle/` |
| `Go` | `*.test` |

`present` is true when `.gitignore` exists; `patterns` is the number of
non-empty, non-comment entries read. Each suggestion carries its `ecosystem`
and whether it is already present. Always exits `0`.

JSON output:

```json
{
  "present": true,
  "patterns": 2,
  "suggested": [
    { "pattern": "/target", "ecosystem": "Rust", "present": false }
  ],
  "missing": ["/target"]
}
```

## `project env`

```text
xfetch dev project env [--json]
```

Compares variable keys across `.env`, `.env.example` and `.env.sample` in the
project root using `reviewers::formats::env::keys`; values are never printed.
Each existing regular file is read up to 256 KiB as UTF-8 (missing files are
ignored; unreadable, oversized or non-UTF-8 files are errors).

The template is the first present file in this order: `.env.example`,
`.env.sample`, `.env`. Every other present file is compared against it:
`missing` lists template keys absent from that file and `extra` lists keys in
that file absent from the template. Keys are unique in first-seen order;
comments, blank lines, invalid variable names and lines inside multi-line
quoted values are skipped, and the optional `export ` prefix is accepted.

JSON output:

```json
{
  "template": ".env.example",
  "files": [
    { "path": ".env", "keys": 2 },
    { "path": ".env.example", "keys": 2 }
  ],
  "missing": [
    { "file": ".env", "key": "DATABASE_URL" }
  ],
  "extra": [
    { "file": ".env", "key": "LOCAL_ONLY" }
  ],
  "in_sync": false
}
```

With no env files the report is `template: null`, empty arrays and
`"in_sync": true` plus `"note": "no env files"`; text output prints
`no .env, .env.example or .env.sample`. Otherwise text output prints
`template: <name>`, one `<name>: N key(s)` line per present file and either
`in sync` or `missing:`/`extra:` blocks with `  <file>: <KEY>` entries. The
command always exits `0` except for usage or read errors.

## `project todo`

```text
xfetch dev project todo [--limit N] [--json]
```

Walks the project with the shared walker (no file-count or depth cap) and scans
readable UTF-8 text files (skipping files with a NUL byte in the first 4096
bytes) for `TODO`, `FIXME`, `HACK` and `XXX` in that precedence order. A marker
is only recognised when it is not preceded by an ASCII alphanumeric character or
`_`. `--limit N` (or `--limit=N`) caps collected markers; the default is
unlimited. There is no per-file size cap.

JSON output:

```json
{
  "scanned": 42,
  "matches": 1,
  "items": [
    {
      "file": "src/main.rs",
      "line": 12,
      "marker": "TODO",
      "text": "// TODO: remove this"
    }
  ]
}
```

`text` is the trimmed line truncated to 200 characters. `scanned` is the number
of walked files and `matches` is the number of items listed after `--limit`.
Text output lists `file:line: [MARKER] text`, or reports that no markers were
found with the scanned file count. Exit code is `0` whether or not markers
exist; invalid `--limit` exits `2`.

## `project scripts`

```text
xfetch dev project scripts [path] [--json] [--type <list>] [--limit N] [--glyphs|--no-glyphs]
```

Lists script files detected by special filename, extension or shebang.

| Argument / option | Values | Default | Notes |
| --- | --- | --- | --- |
| `[path]` | directory | project root | At most one positional directory; must exist and be a directory |
| `--json` | flag | off | Print JSON |
| `--type <list>` | comma-separated type keys | all | Also accepts `--type=<list>`; unknown or empty list is an error |
| `--limit N` | integer | all | Also accepts `--limit=N`; caps listed scripts (unlimited by default, no maximum clamp) |
| `--glyphs` | flag | on | Show a Nerd Font glyph before each name |
| `--no-glyphs` | flag | off | Hide glyphs in text output |

Canonical type keys and accepted aliases:

| Type key | Aliases |
| --- | --- |
| `sh` | `shell` |
| `ps1` | `powershell`, `pwsh` |
| `bat` | `batch`, `cmd` |
| `vbs` | `vbscript` |
| `python` | `py` |
| `ruby` | `rb` |
| `node` | `js`, `ts`, `javascript`, `typescript` |
| `php` | |
| `perl` | `pl` |
| `lua` | |
| `nu` | `nushell` |
| `r` | |
| `julia` | `jl` |
| `tcl` | `expect` |
| `awk` | |
| `sed` | |
| `applescript` | |
| `script` | `other` |

Detection order:

1. Special filenames `Rakefile` and `Gemfile` are detected as `ruby`.
2. Known extensions are detected by type; for example `sh`, `bash`, `zsh`,
   `ksh`, `dash`, `csh`, `tcsh`, `fish` map to `sh`; `js`, `mjs`, `cjs`,
   `ts`, `mts`, `cts` map to `node`; `py`, `pyw` to `python`; `ps1`, `psm1`,
   `psd1` to `ps1`; `bat`, `cmd` to `bat`; `vbs`, `vbe` to `vbs`; `rb`,
   `rake` to `ruby`; `pl`, `pm` to `perl`; `tcl`, `exp`, `expect` to `tcl`;
   `applescript`, `scpt`, `command` to `applescript`. The remaining extensions
   map to `php`, `lua`, `nu`, `r`, `jl` (`julia`), `awk` and `sed`.
3. Files with an unrecognised extension are read up to 256 bytes; a first line
   starting with `#!` is recorded as `interpreter` (truncated to 120
   characters) and classified from its program (including `/usr/bin/env`
   wrappers and interpreter version suffixes). An unknown shebang program maps
   to `script`.

Files that match neither a known filename/extension nor a shebang are skipped.
Results are sorted by relative path, then truncated to `--limit` when given.
There is no script collection cap and the shared project walk has no
file-count or depth cap; `scanned` covers all walked files.

Glyphs: `sh`, `nu`, `script` use U+F120; `ps1`, `bat`, `vbs` use U+F17A;
`python` U+F3E2; `ruby` U+F3A5; `node` U+F3D3; `php` U+F457; `r` U+F4F7;
`applescript` U+F179; `perl`, `lua`, `julia`, `tcl`, `awk`, `sed` U+F121.

Text output (shown with `--no-glyphs`):

```text
2 script file(s) in 18 files scanned

deploy.sh
  scripts/deploy.sh
setup.sh
  setup.sh
```

When no scripts are found: `no script files found (N files scanned)`.

JSON output:

```json
{
  "scanned": 18,
  "count": 1,
  "scripts": [
    {
      "name": "deploy.sh",
      "path": "scripts/deploy.sh",
      "type": "sh",
      "interpreter": null,
      "glyph": "\uf120"
    }
  ]
}
```

`path` is relative to the scanned root. `interpreter` is the shebang line only
when the type was detected from a shebang, otherwise `null`. Exits `2` for
usage errors: non-directory path, unknown option, invalid `--limit`, missing
`--type`/`--limit` value, unknown script type or two positional paths.

## `project languages`

```text
xfetch dev project languages [path] [--primary] [--json] [--limit N] [--glyphs|--no-glyphs]
```

Counts files, bytes and lines per language.

| Argument / option | Values | Default | Notes |
| --- | --- | --- | --- |
| `[path]` | directory | project root | At most one positional directory; must exist and be a directory |
| `--primary` | flag | off | Show only the predominant language (overrides `--limit`) |
| `--json` | flag | off | Print JSON |
| `--limit N` | integer | all | Also accepts `--limit=N`; caps listed languages (unlimited by default, no maximum clamp) |
| `--glyphs` | flag | on | Show a Nerd Font glyph per language |
| `--no-glyphs` | flag | off | Hide glyphs in text output |

Languages are classified by special filename first, then extension. Special
filenames: `Dockerfile`, `Dockerfile.*`, `Dockerfile-*` (Dockerfile);
`CMakeLists.txt` (CMake); `Makefile`, `GNUmakefile`, `BSDMakefile` (Makefile);
`Rakefile`, `Gemfile`, `Vagrantfile`, `Fastfile`, `Podfile` (Ruby);
`.bashrc`, `.bash_profile`, `.bash_login`, `.profile`, `.zshrc`, `.zshenv`,
`.zprofile`, `.kshrc` (Shell).

Extensions by language:

| Language (key) | Extensions |
| --- | --- |
| Rust (`rust`) | `rs` |
| Python (`python`) | `py`, `pyw`, `pyi` |
| JavaScript (`javascript`) | `js`, `mjs`, `cjs`, `jsx` |
| TypeScript (`typescript`) | `ts`, `mts`, `cts`, `tsx` |
| Go (`go`) | `go` |
| C (`c`) | `c`, `h` |
| C++ (`cpp`) | `cpp`, `cc`, `cxx`, `hpp`, `hh`, `hxx`, `h++`, `c++` |
| C# (`csharp`) | `cs` |
| Java (`java`) | `java` |
| Kotlin (`kotlin`) | `kt`, `kts` |
| Swift (`swift`) | `swift` |
| Ruby (`ruby`) | `rb`, `rake`, `gemspec` |
| PHP (`php`) | `php` |
| Shell (`shell`) | `sh`, `bash`, `zsh`, `fish`, `ksh`, `dash`, `csh`, `tcsh` |
| HTML (`html`) | `html`, `htm`, `xhtml` |
| CSS (`css`) | `css`, `scss`, `sass`, `less`, `styl`, `stylus` |
| Lua (`lua`) | `lua` |
| Haskell (`haskell`) | `hs`, `lhs` |
| Zig (`zig`) | `zig` |
| Elixir (`elixir`) | `ex`, `exs` |
| Dart (`dart`) | `dart` |
| R (`r`) | `r`, `rmd` |
| Scala (`scala`) | `scala`, `sc` |
| JSON (`json`) | `json`, `jsonc`, `json5` |
| YAML (`yaml`) | `yml`, `yaml` |
| TOML (`toml`) | `toml` |
| Markdown (`markdown`) | `md`, `mdx`, `markdown` |
| XML (`xml`) | `xml`, `xsd`, `xsl`, `xslt`, `svg` |
| SQL (`sql`) | `sql` |
| Dockerfile (`dockerfile`) | `dockerfile` (plus special filenames above) |
| Makefile (`makefile`) | `mk` (plus special filenames above) |
| CMake (`cmake`) | `cmake` (plus `CMakeLists.txt`) |

Lines are counted for every recognized non-binary file larger than 0 bytes,
skipping files with a NUL byte in the first 4096 bytes; there is no per-file or
total read budget. Bytes and file counts still include all recognized files.
Sorting is by bytes descending, then files descending, then key ascending.
`percent` is the share of total bytes rounded to one decimal.

Text output (shown with `--no-glyphs`):

```text
1 language(s) in 3 files  (1.2 KiB, 42 lines)

Rust     1.2 KiB  100.0%  3 files  42 lines
```

When no languages are detected: `no languages detected (N files scanned)`.

JSON output:

```json
{
  "scanned": 18,
  "count": 2,
  "total_files": 3,
  "total_bytes": 1234,
  "total_lines": 42,
  "languages": [
    {
      "name": "Rust",
      "key": "rust",
      "glyph": "\ue7a8",
      "files": 3,
      "bytes": 1234,
      "lines": 42,
      "percent": 100.0
    }
  ]
}
```

`count` is the number of listed items after `--primary`/`--limit`, while
`total_*` values cover all detected languages. Exits `2` for usage errors:
non-directory path, unknown option, invalid `--limit`, missing `--limit` value
or two positional paths.

## `project frameworks`

```text
xfetch dev project frameworks [path] [--primary] [--kind <list>] [--limit N] [--glyphs|--no-glyphs] [--json]
```

Detects frameworks and tooling from manifests and config filenames.

| Argument / option | Values | Default | Notes |
| --- | --- | --- | --- |
| `[path]` | directory | project root | At most one positional directory; must exist and be a directory |
| `--primary` | flag | off | Show only the first framework after filtering and sorting |
| `--json` | flag | off | Print JSON |
| `--kind <list>` | comma-separated kinds | all | Also accepts `--kind=<list>`; unknown or empty list is an error |
| `--limit N` | integer | all | Also accepts `--limit=N`; caps listed frameworks (unlimited by default, no maximum clamp) |
| `--glyphs` | flag | on | Show a Nerd Font glyph per framework |
| `--no-glyphs` | flag | off | Hide glyphs in text output |

Kinds: `frontend`, `backend`, `mobile`, `desktop`, `ml`, `ui`, `build`,
`testing`. Kind glyphs: frontend U+E736, backend U+F233, mobile U+F3CD,
desktop U+F108, ml U+F1C0, ui U+F1FC, build U+F085, testing U+F0AD. A
framework entry can override its kind glyph (for example React, Vue.js,
Angular and Android).

Manifests parsed for dependencies:

| Manifest | Sections read |
| --- | --- |
| `package.json` | `dependencies`, `devDependencies`, `peerDependencies`, `optionalDependencies` |
| `composer.json` | `require`, `require-dev` |
| `Cargo.toml` | dependency tables |
| `pyproject.toml` | project dependencies and tool/dependency groups |
| `requirements.txt`, `*-requirements.txt`, `requirements-*.txt` | requirement lines |
| `go.mod` | `require` entries |
| `Gemfile` | gem declarations |

Heuristic manifests (`pom.xml`, `build.gradle`, `build.gradle.kts`,
`pubspec.yaml`, `mix.exs`, `*.csproj`, `Package.swift`) are searched for
catalog tokens in the lowercased text. Config patterns match the lowercased
filename when it equals the pattern or starts with it (for example
`next.config.`, `vite.config.`, `tailwind.config.`, `tauri.conf.json`,
`components.json`).

Detected catalog entries by kind:

| Kind | Frameworks |
| --- | --- |
| `frontend` | React, Next.js, Vue.js, Nuxt, Angular, Svelte, SvelteKit, Astro, SolidJS, Preact, Remix, Ember, Blazor |
| `backend` | Axum, Actix Web, Rocket, Warp, Express, Fastify, Koa, NestJS, Hono, Django, Flask, FastAPI, Gin, Echo, Fiber, Chi, GORM, Spring Boot, Quarkus, Micronaut, Laravel, Symfony, Rails, Sinatra, Phoenix, Vapor, ASP.NET Core |
| `mobile` | React Native, Expo, Flutter, Ionic, Android, .NET MAUI |
| `desktop` | Electron, Tauri, Bevy, egui, JavaFX |
| `ml` | PyTorch, TensorFlow, scikit-learn, Streamlit |
| `ui` | Tailwind CSS, Bootstrap, Material UI, Chakra UI, Ant Design, shadcn/ui |
| `build` | Vite, Webpack, Rollup, esbuild, Nx, Turborepo |
| `testing` | pytest, Jest, Vitest, Playwright, Cypress, RSpec, JUnit |

Each framework keeps its sources: manifest or config path, source `kind`
(`manifest` or `config`) and optional version. A single distinct version is
shown as text, multiple distinct versions as `multiple`, and no version as
`null` (`-` in text output). Evidence in text output is the first source path,
or `<path> (+N more)` when several sources exist, after sorting sources by
path then kind. Frameworks are sorted by kind order, then source count
descending, then name.

Text output (shown with `--no-glyphs`):

```text
2 framework(s) in 1 manifest(s)  (4 files scanned)

React      frontend  19.0.0  package.json
Vite       build     6.0.0   package.json (+1 more)
```

When nothing is detected: `no frameworks detected (N files scanned)`.

JSON output:

```json
{
  "scanned": 4,
  "manifests": 1,
  "count": 1,
  "frameworks": [
    {
      "name": "React",
      "key": "react",
      "kind": "frontend",
      "glyph": "\ue7ba",
      "version": "19.0.0",
      "sources": [
        { "path": "package.json", "kind": "manifest", "version": "19.0.0" }
      ]
    }
  ]
}
```

`manifests` counts recognised manifest files seen during the scan. Exits `2`
for usage errors: non-directory path, unknown option, invalid `--limit`,
missing `--limit`/`--kind` value, unknown kind or two positional paths.

## `project size`

```text
xfetch dev project size [--limit N] [--json]
```

Shows the largest files and top-level directories by bytes using the project
walk (no file-count or depth cap). `--limit N` (or `--limit=N`, default
unlimited) caps both lists with no maximum clamp. The sum of all walked file
sizes is reported as `total_bytes`.

Text output uses human-readable binary sizes (`B`, `KiB`, `MiB`, `GiB`,
`TiB`) and sections `largest files:` and `largest directories:`.

JSON output:

```json
{
  "files": 42,
  "total_bytes": 1048576,
  "top_files": [
    { "path": "src/main.rs", "size_bytes": 2048 }
  ],
  "top_dirs": [
    { "path": "src", "size_bytes": 8192 }
  ]
}
```

Top directories are grouped by the first component of the relative path.
Invalid `--limit` exits `2`.

## `project container`

```text
xfetch dev project container [--json]
```

Detects container configuration at the project root:

- root files whose name starts with `Dockerfile` or ends with
  `.Dockerfile`; for each one it records `stages` (number of `FROM` lines),
  `base_images` (image arguments of `FROM`), `expose` (`EXPOSE` arguments),
  `user` (last `USER` value or `null`) and `has_cmd` (`CMD` or `ENTRYPOINT`
  present);
- Compose files: `docker-compose.yml`, `docker-compose.yaml`, `compose.yml`,
  `compose.yaml`;
- `devcontainer`: `.devcontainer/devcontainer.json` or `devcontainer.json`;
- `dockerignore`: `.dockerignore`.

JSON output:

```json
{
  "dockerfiles": [
    {
      "path": "Dockerfile",
      "stages": 1,
      "base_images": ["rust:1.97"],
      "expose": ["8080"],
      "user": "app",
      "has_cmd": true
    }
  ],
  "compose": ["compose.yaml"],
  "devcontainer": false,
  "dockerignore": true
}
```

Text output is `no container configuration found` when neither Dockerfiles nor
Compose files exist, otherwise lists Dockerfile summaries, compose files and
the `.dockerignore`/`devcontainer` booleans. Always exits `0` unless usage
arguments are invalid.

## `project ports`

```text
xfetch dev project ports [--json]
```

Lists ports exposed or published by container files at the project root:

- Dockerfiles whose name starts with `Dockerfile` or ends with `.Dockerfile`
  (sorted by path), emitting each `EXPOSE` argument;
- Compose files in this fixed order: `docker-compose.yml`,
  `docker-compose.yaml`, `compose.yml`, `compose.yaml`, emitting entries from
  service `ports:` lists: short string entries (for example `"8080:80"`) and
  long-form `target:` values.

Entries are emitted in scan order (Dockerfiles first, then Compose files).
`source` is the relative file name, `kind` is `dockerfile` or `compose`,
`service` is the Compose service name or `null` for Dockerfiles, and `port` is
the port string as written with quotes stripped. Malformed or unreadable files
are skipped; missing files are not an error.

JSON output:

```json
{
  "ports": [
    { "source": "Dockerfile", "kind": "dockerfile", "service": null, "port": "8080" },
    { "source": "compose.yaml", "kind": "compose", "service": "web", "port": "8080:80" },
    { "source": "compose.yaml", "kind": "compose", "service": "db", "port": "5432" }
  ]
}
```

Text output prints one `source: port (service)` line per entry, omitting
` (service)` when service is `null`, or `no exposed or published ports found`.
Exits `0` whether or not ports are found; exits `2` only for usage errors.

## `project workspace`

```text
xfetch dev project workspace [--json]
```

Discovers workspaces across Cargo, Node (npm/pnpm/yarn), Go and Python
(uv/Poetry) at the project root:

| Ecosystem | Root declaration | Member manifest | Member fields |
| --- | --- | --- | --- |
| `cargo` | `Cargo.toml` `[workspace].members` | `Cargo.toml` | `[package].name`, `[package].version` |
| `node` (npm/pnpm/yarn) | `package.json` `workspaces` (array or object `packages`) | `package.json` | `name`, `version` |
| `go` | `go.work` `use` paths (single value or `use (...)` block) | `go.mod` | `module` as `name`, `go` directive as `version` |
| `python` (uv/Poetry) | `pyproject.toml` `[tool.uv.workspace].members` and `[tool.poetry] packages` (`include`/`from` or string entries) | `pyproject.toml` | `[project].name`/`version` or `[tool.poetry].name`/`version` |

Member patterns accept exact relative paths and `prefix/*` globs (immediate
child directories containing the ecosystem manifest); patterns are trimmed and
a leading `./` is ignored. Unreadable or unparsable member manifests are
skipped. Members are sorted by relative `path`, then `ecosystem`, then `name`;
`ecosystems` lists the detected workspace ecosystems in discovery order
(Cargo, Node, Go, Python).

Dependency versions feed duplicate detection from:

- Cargo member `dependencies`, `dev-dependencies` and `build-dependencies`
  (string or table `version`), plus duplicate packages in a root `Cargo.lock`;
- Node member `dependencies`, `devDependencies`, `peerDependencies` and
  `optionalDependencies`;
- Go member `require` entries (single or block form, `v` versions);
- Python `[project].dependencies` and `[tool.poetry].dependencies` (excluding
  `python`).

`duplicate_versions` merges those sources per `(ecosystem, dependency name)` and
lists entries sorted by `ecosystem` then `name` with more than one distinct
version, each with sorted `versions`.

JSON output when a workspace exists:

```json
{
  "is_workspace": true,
  "ecosystems": ["cargo", "node"],
  "members": [
    { "path": "crates/api", "name": "api", "version": "0.1.0", "ecosystem": "cargo" },
    { "path": "packages/ui", "name": "@app/ui", "version": "1.2.0", "ecosystem": "node" }
  ],
  "duplicate_versions": [
    { "ecosystem": "cargo", "name": "syn", "versions": ["1.0.109", "2.0.90"] },
    { "ecosystem": "node", "name": "left-pad", "versions": ["1.0.0", "2.0.0"] }
  ]
}
```

Text output:

```text
ecosystems: cargo, node
workspace members: 2
  crates/api (api 0.1.0, cargo)
  packages/ui (@app/ui 1.2.0, node)
duplicate dependency versions:
  cargo syn: 1.0.109, 2.0.90
  node left-pad: 1.0.0, 2.0.0
```

Text output lists `ecosystems: ...`, `workspace members: N`, one
`  path (name version, ecosystem)` line per member, and then
`no duplicate dependency versions` or `duplicate dependency versions:` with
`  ecosystem name: versions` lines. Without a workspace, text output is
`not a workspace` and JSON has `is_workspace: false` with empty `ecosystems`,
`members` and `duplicate_versions` arrays. Exits `0` for non-workspace projects, `2` for usage errors,
malformed root `Cargo.toml`, `package.json` or `pyproject.toml`, or an unreadable
root workspace file.

## `project deps`

```text
xfetch dev project deps [--json]
```

Summarises lockfiles at the project root:

| Manager | File | `entries` |
| --- | --- | --- |
| `cargo` | `Cargo.lock` | number of `[[package]]` entries |
| `npm` | `package-lock.json` | `packages` object size, else `dependencies` size, else dev + prod package counts |
| `pnpm` | `pnpm-lock.yaml` | lines starting with two spaces and `/` or `'` |
| `yarn` | `yarn.lock` | non-indented lines ending with `:` |
| `poetry` | `poetry.lock` | `[[package]]` lines |
| `uv` | `uv.lock` | `[[package]]` lines |
| `pip` | `requirements.txt` | non-empty non-comment lines |
| `go` | `go.sum` | non-empty lines |
| `bundler` | `Gemfile.lock` | `null` (`?` in text) |
| `composer` | `composer.lock` | package count (`packages`, `dependencies`, or dev + prod) |

`mixed` is true when more than one manager lockfile exists.

JSON output:

```json
{
  "managers": [
    { "manager": "cargo", "file": "Cargo.lock", "entries": 42 }
  ],
  "mixed": false
}
```

Text output prints one row per manager or `no lockfiles found`, plus
`warning: multiple ecosystems with lockfiles` when `mixed` is true. Always
exits `0`.

## `project ci`

```text
xfetch dev project ci [--json]
```

Detects CI configuration files: `.gitlab-ci.yml`, `.circleci/config.yml`,
`azure-pipelines.yml`, `Jenkinsfile`, `.travis.yml`, `bitbucket-pipelines.yml`,
`.drone.yml` and `.github/workflows/*.yml` / `*.yaml`. For GitHub workflows it
extracts `name` (first `name:` line) and `triggers` (`on:` inline value or
indented top-level keys).

JSON output:

```json
{
  "files": [".github/workflows/ci.yml"],
  "workflows": [
    {
      "path": ".github/workflows/ci.yml",
      "name": "CI",
      "triggers": ["push", "pull_request"]
    }
  ]
}
```

Text output starts with `CI configs: N`, lists the files and adds
`  <path> -> <name> [trigger, ...]` for named workflows. With no files it
prints `no CI configuration found`. Always exits `0`.

## Related documents

- [Overview](../01-overview.md)
- [Usage](../02-usage.md)
- [Feature contracts](../03-feature-contracts.md)
- [Layer structure](../structure.md)
- [project in Spanish](../../es/features/project.md)
