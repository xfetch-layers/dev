# release feature

[Español](../../es/features/release.md)

Release preflight and semantic version consistency checks. Read-only and
offline; it never commits, tags, publishes or edits files. Git-side release
checks (clean worktree and release tag) live in the `git` layer:
`xfetch git release <version>`.

## Command morphology

```text
xfetch dev release [check] [--json]
xfetch dev release check [--json]
xfetch dev release semver [version] [--json]
xfetch dev release notes [version] [--path <file>] [--json]
```

`xfetch dev release` without a subcommand is the default `check` command. When
the first argument starts with `-`, it is forwarded to `check`, so
`xfetch dev release --json` works.

Help forms:

- `xfetch dev release --help` (or `-h`, `help`) prints feature help.
- `xfetch dev release check --help`, `xfetch dev release semver --help` and
  `xfetch dev release notes --help` print command help.

All commands accept `-h`/`--help` and `--json`. Unknown arguments or
subcommands exit `2`. Relative paths use the layer request working directory.

## `release` / `release check`

```text
xfetch dev release [check] [--json]
```

Verifies that all release version sources agree:

| Source | Field |
| --- | --- |
| `Cargo.toml` | `package.version` |
| `xfetch-layer.json` | `version` |
| `index.json` | `entries[0].version` |
| `CHANGELOG.md` | contains the manifest version, or the Cargo version if the manifest is missing |

The report has these checks, each with status `ok` or `warn`:

| Check | OK when |
| --- | --- |
| `cargo version` | `Cargo.toml` version exists |
| `layer manifest` | `xfetch-layer.json` version exists |
| `index version` | `index.json` entry version exists |
| `version consistency` | all present versions are equal |
| `semver` | every present version is valid SemVer 2.0.0 |
| `changelog` | `CHANGELOG.md` mentions the version |

`valid` is true only when Cargo, manifest and index versions are all present,
valid and consistent. A missing changelog entry is a warning, not a failure. A
missing manifest or mismatched version fails the check (exit `2`). Git
cleanliness and release tag checks are provided by the `git` layer:
`xfetch git release <version>`.

Text output:

```text
release: 0.1.0
valid: yes

[ok] cargo version        0.1.0
[ok] layer manifest       0.1.0
[ok] index version        0.1.0
[ok] version consistency  all versions match
[ok] semver               all versions are valid semver
[ok] changelog            mentions 0.1.0
```

JSON output:

```json
{
  "version": "0.1.0",
  "valid": true,
  "checks": [
    { "check": "cargo version", "status": "ok", "detail": "0.1.0" },
    { "check": "version consistency", "status": "ok", "detail": "all versions match" }
  ]
}
```

`version` is the manifest version or, if missing, the Cargo version (`null` if
neither exists). Exit code is `0` when valid, `2` otherwise.

## `release semver`

```text
xfetch dev release semver [version] [--json]
```

Without an argument, validates every version found in `Cargo.toml`,
`xfetch-layer.json` and `index.json` (missing sources are skipped). With an
argument, validates only that value as source `argument`.

Accepted versions follow the layer's semver check: an optional leading `v`,
`major.minor.patch` numeric core, an optional `-prerelease` whose dot-separated
parts are non-empty ASCII alphanumerics or `-`, and optional `+build` metadata
(build metadata is ignored for validation). Invalid shapes such as `1.2` or
`main` are rejected.

Text output:

```text
[ok] 0.1.0 Cargo.toml
[ok] 0.1.0 xfetch-layer.json
[ok] 0.1.0 index.json
```

JSON output:

```json
{
  "valid": true,
  "invalid": 0,
  "versions": [
    { "source": "Cargo.toml", "version": "0.1.0", "valid": true },
    { "source": "xfetch-layer.json", "version": "0.1.0", "valid": true },
    { "source": "index.json", "version": "0.1.0", "valid": true }
  ]
}
```

With an explicit argument, `source` is `"argument"`. Exit code is `0` when
`invalid` is zero, `2` otherwise.

## `release notes`

```text
xfetch dev release notes [version] [--path <file>] [--json]
```

Extracts the Markdown body of one changelog version heading using
`reviewers::changelog::notes`. Without a version it uses the project version
from `xfetch-layer.json` or `Cargo.toml`; `--path` defaults to
`CHANGELOG.md` in the project root. Version matching ignores an optional `v`
and is case-insensitive; headings inside fenced code blocks are ignored.

Text output is the section body (or `no notes for <version>` when empty). JSON
returns `path`, `version`, `found` and `notes`. A missing section exits `2`.

## Related documents

- [Overview](../01-overview.md)
- [Usage](../02-usage.md)
- [Feature contracts](../03-feature-contracts.md)
- [Release guide](../06-release.md)
- [Layer structure](../structure.md)
- [release in Spanish](../../es/features/release.md)
