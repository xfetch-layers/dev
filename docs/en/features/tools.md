# tools feature

[Español](../../es/features/tools.md)

Installed tool versions, environment facts and toolchain pin checks. Read-only
and offline.

## Command morphology

```text
xfetch dev tools [versions|list] [--json]
xfetch dev tools versions [--json]
xfetch dev tools list [--json]
xfetch dev tools env [--json]
xfetch dev tools path [name...] [--json]
xfetch dev tools paths [name...] [--json]
xfetch dev tools toolchain [--json]
```

`xfetch dev tools` without a subcommand is the default `versions` command.
`list` is an alias of `versions` and `paths` is an alias of `path`. When the
first argument starts with `-`, it is forwarded to `versions`, so
`xfetch dev tools --json` works.

Help forms:

- `xfetch dev tools --help` (or `-h`, `help`) prints feature help.
- `xfetch dev tools <command> --help` prints command help.

Every subcommand accepts `-h`/`--help` and `--json`. Unknown options or
subcommands exit `2`. `toolchain` takes no path arguments; pin files are read from the
project root resolved from the layer request working directory.

## `tools` / `tools versions` / `tools list`

```text
xfetch dev tools [versions|list] [--json]
```

Runs a fixed list of version commands and reports the first non-empty output
line (stdout first, then stderr):

| Tool | Command |
| --- | --- |
| `rustc` | `rustc --version` |
| `cargo` | `cargo --version` |
| `git` | `git --version` |
| `node` | `node --version` |
| `npm` | `npm --version` |
| `pnpm` | `pnpm --version` |
| `yarn` | `yarn --version` |
| `python3` | `python3 --version` |
| `pip3` | `pip3 --version` |
| `go` | `go version` |
| `java` | `java -version` |
| `docker` | `docker --version` |
| `make` | `make --version` |
| `cmake` | `cmake --version` |
| `bun` | `bun --version` |
| `deno` | `deno --version` |
| `uv` | `uv --version` |
| `rustup` | `rustup --version` |
| `terraform` | `terraform version` |
| `kubectl` | `kubectl version --client` |
| `helm` | `helm version --short` |
| `podman` | `podman --version` |
| `just` | `just --version` |
| `task` | `task --version` |
| `shellcheck` | `shellcheck --version` |

Missing tools, tools that cannot be spawned and commands that exit
unsuccessfully (for example the macOS `/usr/bin/java` stub without a Java
runtime) become `not found` in text output and `null` in JSON. Missing tools
never fail the command.

Text output:

```text
rustc: rustc 1.97.0 (abc123 2026-01-01)
cargo: cargo 1.97.0
git: git version 2.56.1
node: not found
```

JSON output is an object keyed by every tool name above; values are strings or
`null`.

```json
{
  "rustc": "rustc 1.97.0 (abc123 2026-01-01)",
  "cargo": "cargo 1.97.0",
  "git": "git version 2.56.1",
  "node": null
}
```

Exits `0` unless usage arguments are invalid.

## `tools env`

```text
xfetch dev tools env [--json]
```

Snapshots environment facts without printing secret values:

| Field | Source |
| --- | --- |
| `os` | Rust target OS (`std::env::consts::OS`) |
| `arch` | Rust target architecture |
| `family` | Rust target family |
| `shell` | `SHELL` or `null` |
| `terminal` | `TERM` or `null` |
| `lang` | `LANG` or `null` |
| `lc_all` | `LC_ALL` or `null` |
| `timezone` | `TZ` or `null` |
| `ci` | CI provider detection (below) |
| `path_entries` | Number of entries in `PATH` |
| `secret_env_vars` | Count of non-empty environment variable names containing `KEY`, `TOKEN`, `SECRET`, `PASS`, `CREDENTIAL` or `AUTH` (case-insensitive); names and values are never printed |

CI provider detection checks, in order: `GITHUB_ACTIONS` (`github`),
`GITLAB_CI` (`gitlab`), `CIRCLECI` (`circleci`), `TRAVIS` (`travis`),
`JENKINS_URL` (`jenkins`), `BUILDKITE` (`buildkite`), `TF_BUILD` (`azure`),
`DRONE` (`drone`), then `CI=true` or `CI=1` (`unknown`), otherwise `local`.

Text output:

```text
os: linux (x86_64, unix)
shell: /usr/bin/zsh
terminal: xterm-256color
lang: en_US.UTF-8
lc_all: unset
timezone: unset
ci: local
path entries: 12
secret-like env vars set: 3
```

JSON output:

```json
{
  "os": "linux",
  "arch": "x86_64",
  "family": "unix",
  "shell": "/usr/bin/zsh",
  "terminal": "xterm-256color",
  "lang": "en_US.UTF-8",
  "lc_all": null,
  "timezone": null,
  "ci": "local",
  "path_entries": 12,
  "secret_env_vars": 3
}
```

Exits `0` unless usage arguments are invalid.

## `tools path`

```text
xfetch dev tools path [name...] [--json]
xfetch dev tools paths [name...] [--json]
```

`paths` is an alias of `path`. Locates each named executable (default: every
tool in the versions table) across
`PATH` entries, keeping only executable files. Duplicate installations are
flagged.

Text output prints `name: path`, `name: not found`, or `name: N matches`
followed by each path, then a `duplicates: N` line. JSON returns `tools` entries
with `name`, `paths` and `duplicate`, plus a `duplicates` count. The command
always exits `0` unless arguments are invalid.

## `tools toolchain`

```text
xfetch dev tools toolchain [--json]
```

Reads toolchain pins from the project root and compares them with installed
tools:

| Pin source | Tool | Value |
| --- | --- | --- |
| `rust-toolchain.toml` | `rust` | `toolchain.channel` |
| `rust-toolchain` | `rust` | first non-empty line (used when `rust-toolchain.toml` has no channel) |
| `.nvmrc`, `.node-version` | `node` | first non-empty line |
| `.python-version` | `python` | first non-empty line |
| `.ruby-version` | `ruby` | first non-empty line |
| `.tool-versions` | mapped plugin | second whitespace-separated field per line; `nodejs`→`node`, `python`→`python`, `golang`→`go`, `ruby`→`ruby`, `rust`→`rust`, anything else→`other` |
| `go.mod` | `go` | first line starting with `go ` |
| `package.json` | `node` | `engines.node` |

Installed versions come from `rustc --version`, `node --version`,
`python3 --version`, `ruby --version` and `go version`. A pin matches when the
normalised expected version (trimmed, leading `v` removed, lowercased) is
contained in the lowercased installed output, or when any numeric/dotted part
of the expected version is contained in the installed output. Missing tools or
unmatched pins are counted as mismatches; the command still exits `0`.

Text output (no pins):

```text
no pinned toolchain files found
```

Text output (pins found):

```text
pinned tools: 2  mismatches: 1

rust     expected 1.97.0        installed rustc 1.97.0 (...)     ok         (rust-toolchain.toml)
node     expected 22            installed not found              mismatch   (.nvmrc)
```

JSON output:

```json
{
  "pins": 2,
  "mismatches": 1,
  "toolchain": [
    {
      "tool": "rust",
      "expected": "1.97.0",
      "source": "rust-toolchain.toml",
      "installed": "rustc 1.97.0 (...)",
      "matches": true
    },
    {
      "tool": "node",
      "expected": "22",
      "source": ".nvmrc",
      "installed": null,
      "matches": false
    }
  ]
}
```

Exits `0` even when mismatches exist; invalid usage exits `2`.

## Related documents

- [Overview](../01-overview.md)
- [Usage](../02-usage.md)
- [Feature contracts](../03-feature-contracts.md)
- [Layer structure](../structure.md)
- [tools in Spanish](../../es/features/tools.md)
