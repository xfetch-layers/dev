# git feature

Repository state, history and hygiene for the current project.

```bash
xfetch dev git [status] [--json|--short]
```

## Commands

| Command | Description |
| --- | --- |
| `git` / `git status` | Repository, branch, commit, status and upstream |
| `git branch` | Local branches with upstream, ahead/behind and markers |
| `git tags` | Tags, latest tag and commits since it |
| `git since [ref]` | Commits, files and authors since a reference |
| `git stash` | Stash entries |
| `git changelog` | Draft a changelog from conventional commits |
| `git commit <msg>` | Validate a commit message |
| `git hooks` | Git hooks and their state |
| `git tracked-ignored` | Tracked files that match `.gitignore` |
| `git large` | Largest tracked files |
| `git binary` | Tracked binary files |

Every command accepts `--json`. `status` also accepts `--short`, `large` accepts
`--limit`/`--threshold`, `binary` accepts `--limit`, `since`/`changelog` accept a
reference and `commit` accepts `--free`.

## Examples

```bash
xfetch dev git
xfetch dev git --short
xfetch dev git branch --json
xfetch dev git changelog --since v0.1.0
xfetch dev git commit "feat(git): add tags command"
xfetch dev git large --limit 10 --threshold 256
```

## Behavior

- The feature runs `git` from the layer request working directory.
- `status` fails when the directory is not inside a git repository; commands
  that cannot run report an empty result instead.
- It does not modify the repository, install hooks or use the network.
- Missing upstream information is reported as `none` in text and `null` in JSON.
- Output is bounded; long lists are capped and large diffs are never printed.

Run `xfetch dev git <command> --help` for exact options.
