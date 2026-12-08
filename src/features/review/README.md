# review feature

Validate documents and report structural errors.

```bash
xfetch dev review doc <path> [--format auto|json|jsonc|toml|markdown] [--json]
```

## Commands

```bash
xfetch dev review doc README.md
xfetch dev review doc Cargo.toml --format toml
xfetch dev review doc config.jsonc --format jsonc
xfetch dev review doc package.json --json
xfetch dev review doc --help
```

## Formats

- `auto`: infer the format from `.json`, `.jsonc`, `.toml`, `.md` or
  `.markdown`
- `json`: strict JSON
- `jsonc`: JSON with comments
- `toml`: TOML
- `markdown`: balanced fenced code blocks, ATX heading spacing and control
  characters

The Markdown check is structural. It is not a full CommonMark linter.

## Output

A valid document prints:

```text
ok: README.md (markdown)
```

An invalid document prints the path, format and each error, and exits with code
`2`.

`--json` prints:

```json
{
  "path": "README.md",
  "format": "markdown",
  "valid": false,
  "errors": ["line 2: unclosed fenced code block"]
}
```

## Behavior

- Relative paths are resolved against the layer request working directory.
- Files are limited to 4 MiB.
- Files must be valid UTF-8.
- The feature reads one document and does not modify files or use the network.
