# tools feature

Show versions of common development tools.

```bash
xfetch dev tools [--json]
```

## Commands

```bash
xfetch dev tools
xfetch dev tools --json
xfetch dev tools --help
```

## Output

The default output prints one line per tool:

```text
rustc: rustc 1.100.1
cargo: cargo 1.100.1
git: git version 2.56.1
node: not found
```

`--json` returns an object keyed by tool name. Missing tools use `null`.

The tool list includes Rust, Cargo, Git, Node.js, npm, pnpm, Yarn, Python, pip,
Go, Java, Docker, Make and CMake.

## Behavior

- Versions are read from each tool's version command.
- The first non-empty output line is used.
- Missing tools do not fail the command.
- The feature does not install tools or use the network.
