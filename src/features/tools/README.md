# tools feature

Installed tool versions, environment facts and toolchain pin checks.

```bash
xfetch dev tools [versions] [--json]
```

## Commands

| Command | Description |
| --- | --- |
| `tools` / `tools versions` | Installed tool versions |
| `tools env` | OS, shell, terminal, CI, locale and PATH snapshot |
| `tools toolchain` | Pinned versions vs installed tools |

All commands accept `--json`.

## Examples

```bash
xfetch dev tools
xfetch dev tools env
xfetch dev tools toolchain --json
```

## Output

The versions command prints one line per tool:

```text
rustc: rustc 1.100.1
cargo: cargo 1.100.1
git: git version 2.56.1
node: not found
```

`--json` returns an object keyed by tool name. Missing tools use `null`.

The tool list includes Rust, Cargo, Git, Node.js, npm, pnpm, Yarn, Python, pip,
Go, Java, Docker, Make and CMake. `env` never prints secret-looking variables.

`toolchain` reads pins from `rust-toolchain.toml`, `rust-toolchain`, `.nvmrc`,
`.python-version`, `go.mod` and similar files.

## Behavior

- Versions are read from each tool's version command.
- Missing tools do not fail the command.
- The feature does not install tools or use the network.

Run `xfetch dev tools <command> --help` for exact options.
