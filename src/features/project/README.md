# project feature

Show project markers, detected languages and package managers.

```bash
xfetch dev project [--json]
```

## Commands

```bash
xfetch dev project
xfetch dev project --json
xfetch dev project --help
```

## Output

The report contains:

- project name, taken from the working directory name
- canonical project root
- detected languages
- detected package managers
- marker files that were found

`--json` prints the same fields as a JSON object.

## Behavior

- The feature inspects the layer request working directory.
- Detection is based on known marker files such as `Cargo.toml`,
  `package.json`, `pyproject.toml`, `go.mod`, `CMakeLists.txt` and lockfiles.
- It does not execute project tools or use the network.
