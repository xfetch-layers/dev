# summary feature

One-shot overview of the project, git state and key tools.

```bash
xfetch dev summary [--json]
```

## Output

- project detection (markers, languages, package managers)
- git context (repository, branch, commit, status, upstream) when available
- versions of `rustc`, `cargo`, `node`, `python3`, `go` and `docker`

## Example

```bash
xfetch dev summary
xfetch dev summary --json
```

`--json` returns a single object with `project`, `git` (or `null` outside a
repository) and `tools`.

## Behavior

- Runs the same read-only detection used by the `project`, `git` and `tools`
  features.
- Missing tools use `null`.
- It does not modify the repository or use the network.
