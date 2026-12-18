# check feature

[Español](../../es/features/check.md)

Detects project formatters, linters and tests and optionally runs them. The
command only reports detected commands by default; `--run` executes available
commands without installing anything.

## Command morphology

```text
xfetch dev check [--list] [--run] [--json]
```

Options:

| Option | Description |
| --- | --- |
| `--list` | Report detected commands without running them (default mode) |
| `--run` | Execute every detected command whose program is available on `PATH` |
| `--json` | Print a JSON object |
| `-h`, `--help` | Print command help |

`--list` and `--run` are processed in argument order, so the last one wins.
Unknown arguments exit `2`. The project root is the layer request working
directory; commands run from that directory.

## Detection matrix

| Project marker | Detected commands |
| --- | --- |
| `Cargo.toml` | `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` |
| `package.json` with `scripts` | `lint`, `typecheck`, `test`, `build` that exist in `scripts`, run as `<manager> run <script>` |
| `pyproject.toml` with `[tool.ruff]` | `ruff check .` |
| `pyproject.toml` with `[tool.pytest]` | `pytest` |
| `Makefile` with a `check:` target | `make check` |
| `go.mod` | `gofmt -l .`, `go vet ./...`, `go test ./...` |
| `Justfile`, `justfile` or `.justfile` defining `check` | `just check` |
| `Taskfile.yml`/`.yaml` or `taskfile.yml`/`.yaml` defining `check` | `task check` |
| `build.gradle` or `build.gradle.kts` | `gradle check` |
| `pom.xml` | `mvn test` |
| `CMakeLists.txt` with `build/CMakeCache.txt` | `cmake --build build` |

For Node projects the manager is selected from lockfiles in this order:
`pnpm-lock.yaml` → `pnpm`; `yarn.lock` → `yarn`; `bun.lockb` or `bun.lock` →
`bun`; otherwise `npm`. Only detected commands are considered; nothing is
installed.

## Behavior and output

If no commands are detected, text output is
`no known formatter, linter or test command detected` and JSON output is
`{ "commands": [] }`; exit code is `0`.

For each detected command the report includes:

- `label`, `program`, `args` and `available` (whether the program exists on
  `PATH`);
- with `--run` and an available program, the entry also includes `ran: true`,
  `success: true|false` and, when non-empty, `stderr` (captured output is
  bounded to 96 KiB).

Text report status per command is `available` or `missing` in report-only
mode, and `ok`, `failed` or `missing` with `--run`. Failed commands print their
`stderr` after the status line.

JSON output:

```json
{
  "commands": [
    {
      "label": "cargo test",
      "program": "cargo",
      "args": ["test"],
      "available": true,
      "ran": true,
      "success": false,
      "stderr": "test result: FAILED"
    }
  ]
}
```

Exit code is `0` when reporting or when all executed commands succeed; `2`
when `--run` is given and any command fails.

## Related documents

- [Overview](../01-overview.md)
- [Usage](../02-usage.md)
- [Feature contracts](../03-feature-contracts.md)
- [Layer structure](../structure.md)
- [check in Spanish](../../es/features/check.md)
