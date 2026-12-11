# summary feature

One-shot overview of the project and key tools.

```bash
xfetch dev summary [--json]
```

## Output

- project detection (markers, languages, package managers)
- versions of `rustc`, `cargo`, `node`, `python3`, `go` and `docker`

Git state lives in the separate `git` layer (`xfetch git`). Run both when you
need a repository overview:

```bash
xfetch git --short
xfetch dev summary
```

## Example

```bash
xfetch dev summary
xfetch dev summary --json
```

`--json` returns a single object with `project` and `tools`.

## Behavior

- Runs the same read-only detection used by the `project` and `tools` features.
- Missing tools use `null`.
- It does not modify the repository or use the network.
