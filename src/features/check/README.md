# check feature

Detect and optionally run project formatters, linters and tests.

```bash
xfetch dev check [--list] [--run] [--json]
```

## Detection

| Project | Commands |
| --- | --- |
| Rust (`Cargo.toml`) | `cargo fmt --check`, `cargo clippy`, `cargo test` |
| Node (`package.json`) | `lint`, `typecheck`, `test`, `build` via the lockfile's manager |
| Python (`pyproject.toml`) | `ruff check`, `pytest` when configured |
| Make (`Makefile`) | `make check` when a `check` target exists |

## Examples

```bash
xfetch dev check
xfetch dev check --json
xfetch dev check --run
```

By default the command only reports which commands were detected and whether
their program is installed. `--run` executes every available command and exits
with code `2` if any of them fail.

## Behavior

- Commands run from the project root.
- Only detected commands are run; nothing is installed.
- Output is bounded and uses the local tools only.
