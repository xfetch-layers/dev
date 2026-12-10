# review feature

Validate documents, links, shell scripts, changelogs and JSON schemas.

```bash
xfetch dev review <command> [options]
```

## Commands

| Command | Description |
| --- | --- |
| `review doc <path>` | Validate JSON, JSONC, TOML or Markdown |
| `review links <path>` | Check relative Markdown links and heading anchors |
| `review shell <path>...` | Syntax-check shell scripts with `<shell> -n` |
| `review changelog [path]` | Validate a Keep a Changelog file |
| `review toc <path>` | Print a Markdown table of contents |
| `review schema check <doc>` | Validate JSON against a JSON Schema subset |

Every command accepts `--json` and exits with code `2` on validation errors.

## doc

```bash
xfetch dev review doc README.md
xfetch dev review doc Cargo.toml --format toml
xfetch dev review doc config.jsonc --format jsonc
xfetch dev review doc package.json --json
```

Formats: `auto`, `json`, `jsonc`, `toml`, `markdown`. `auto` infers from the
extension. The Markdown check covers balanced fences, ATX heading spacing and
control characters; it is not a full CommonMark linter.

## links

```bash
xfetch dev review links README.md
```

Resolves relative links and `#anchors` within the file. External URLs are
ignored.

## shell

```bash
xfetch dev review shell scripts/*.sh --shell bash
```

Runs the selected interpreter with `-n`; nothing is executed.

## changelog

```bash
xfetch dev review changelog
xfetch dev review changelog CHANGELOG.md --json
```

Checks the Keep a Changelog shape: title, `Unreleased`/version sections, dates
and recognised change groups.

## toc

```bash
xfetch dev review toc README.md
xfetch dev review toc README.md --check
```

Prints a table of contents, or verifies that `#anchor` links resolve to
headings with `--check`.

## schema

```bash
xfetch dev review schema check manifest.json --schema schema.json
```

Validates JSON against a subset of JSON Schema: `type`, `required`,
`properties`, `additionalProperties`, `items`, `enum`, `const`, `minLength`,
`maxLength`, `minimum` and `maximum`.

## Behavior

- Relative paths are resolved against the layer request working directory.
- Files are limited to 4 MiB and must be valid UTF-8.
- The feature reads only and does not modify files or use the network.

Run `xfetch dev review <command> --help` for exact options.
