# release feature

Release preflight and version consistency.

```bash
xfetch dev release [check|semver] [--json]
```

## Commands

| Command | Description |
| --- | --- |
| `release` / `release check` | Verify versions, changelog, git state and tag |
| `release semver [version]` | Validate semver values |

## check

```bash
xfetch dev release check
xfetch dev release check --json
```

Compares `Cargo.toml`, `xfetch-layer.json`, `index.json` and `CHANGELOG.md`,
then reports git cleanliness and whether the release tag exists.

The command succeeds only when the checked versions agree and all manifests are
present; missing changelog entries, a dirty tree or a missing tag are reported
as warnings.

## semver

```bash
xfetch dev release semver
xfetch dev release semver 0.2.0
xfetch dev release semver v1.2.3-rc.1+build
```

Without an argument, validates every version found in the manifests. Invalid
versions exit with code `2`.

## Behavior

- Relative paths are resolved from the project root.
- Git checks are skipped gracefully outside a repository.
- It does not create tags, commit, publish or use the network.
