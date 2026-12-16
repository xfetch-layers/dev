# Dev troubleshooting

## `unknown command or layer 'dev'`

Install the layer and confirm it is on the layer path:

```bash
xfetch layer install dev
xfetch layer list
```

If you are testing a local checkout, install it directly:

```bash
xfetch layer install .
```

## The layer installs but commands do not appear in `xfetch --help`

Layers own their own help and are not injected into the core help, shell
completions or man page. Use:

```bash
xfetch dev --help
xfetch dev project --help
xfetch layer list
```

## A global flag is not applied by the layer

Global flags must come before the layer name. Everything after `dev` is passed
to the layer:

```bash
# Correct: global JSON output
xfetch --json dev summary

# This is a feature-level flag, not a global one
xfetch dev summary --json
```

## The wrong project is analyzed

Commands resolve the project from the layer request working directory (the
directory where `xfetch` was invoked). Run xfetch from the project root or use
the `--config`/command context that points at the intended project.

## A command exits with code 2

Exit code `2` means invalid input or a validation failure. Read stderr and the
JSON report:

```bash
xfetch dev review doc README.md --json
```

Common causes: an unsupported `--format`, a missing required path, an invalid
`--limit`, a missing schema file, a malformed changelog or a failing
`check --run` command.

## `review shell` fails

The interpreter selected with `--shell` must exist on `PATH`. Install `bash`,
`sh` or `zsh`, or choose another shell:

```bash
xfetch dev review shell script.sh --shell sh
```

The command only runs `<shell> -n`; it does not execute the script.

## `review doc` rejects a valid Markdown file

The Markdown check is a structural health check (required level-1 heading,
fenced blocks, inline code, emphasis markers, front matter, ATX heading spacing,
control characters), not a full CommonMark linter. Remove the reported issue or
validate with your normal project linter.

## `check --run` reports failures

`check --run` exits `2` when any detected command fails. The report includes
the command and its stderr. Run the failing command manually (for example
`cargo clippy` or `pnpm test`) and fix it. Use `xfetch dev check --list` to
inspect detection without executing.

## `tools` says a tool is missing

The layer only reads the tools on `PATH`; it never installs them. Install the
tool or fix `PATH`, then rerun:

```bash
xfetch dev tools versions
xfetch dev tools toolchain --json
```

## `release check` reports warnings

A missing changelog entry is a warning, not a failure. Version mismatches or
missing manifests are failures. Git cleanliness and release tag checks belong to
the `git` layer; run `xfetch git release <version>` after committing and tagging.

## A catalog install uses old code

A catalog install builds committed repository content. Commit and push the
change, or test the working tree with:

```bash
xfetch layer install .
```

`XFETCH_LAYER_REPO` and `XFETCH_LAYER_INDEX` can point at a fork or a local
catalog for testing.

## Windows and path issues

Use the same path style as the host shell and quote paths with spaces. The
layer returns native paths and does not rewrite them. For `review shell`, a
Unix shell must be available on `PATH`.

## Logs and diagnostics

Run with core diagnostics before the layer name:

```bash
xfetch --log-level debug dev project doctor
xfetch --verbose dev check --list
```

Capture stderr separately when reporting a bug. Do not include secrets or
private project data in issues.

## Related documents

- [Usage](02-usage.md)
- [Feature contracts](03-feature-contracts.md)
- [Testing](05-testing.md)
- [Release](06-release.md)
