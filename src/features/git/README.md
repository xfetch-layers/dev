# git feature

Show repository context for the current project.

```bash
xfetch dev git [--json|--short]
```

## Commands

```bash
xfetch dev git
xfetch dev git --short
xfetch dev git --json
xfetch dev git --help
```

## Output

The default output includes:

- repository name
- repository root
- current branch
- short commit and subject
- clean or dirty status with staged, modified, untracked and conflicted counts
- upstream branch, ahead and behind counts when configured

`--short` prints a one-line summary such as `repo@branch commit` and marks a
dirty tree with `*`.

`--json` prints the same information as a JSON object.

## Behavior

- The feature runs `git` from the layer request working directory.
- It fails when the directory is not inside a git repository.
- It does not modify the repository or use the network.
- Missing upstream information is reported as `none` in text output and `null`
  in JSON output.
