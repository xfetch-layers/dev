# Candidates and boundaries

[Structure index](../structure.md) · [Español](../../es/structure/05-candidates-and-boundaries.md)

## Candidate developer utilities

Read-only, offline additions that fit the `dev` layer and do **not** overlap
the `security` layer. They keep the feature contract (`--help`, `--json` where
structured, documented IO limits, no network, no secret output) and exit with
code `2` on validation errors.

| Candidate | Command | Why it fits |
| --- | --- | --- |
| Script inventory | `xfetch dev project tasks` | List `package.json` scripts, Makefile targets, justfile/Taskfile tasks and Cargo aliases. |
| Tool doctor | `xfetch dev tools doctor` | Compare toolchain pins and CI requirements against installed tools. |
| CI explain | `xfetch dev ci explain` | Summarize workflow jobs, matrix and triggers from local files. |

## Boundary with the `git` layer

Git state inspection and Git-specific checks (including merge conflict markers)
belong to the separate `git` layer; neither the library nor `dev` performs them.

## Boundary with the `security` layer

The `security` layer owns inventory collection, OpenSSH signing/verification,
report comparison and file metadata (permissions, owner, mode, inode, sizes,
timestamps). Hashing, manifest generation, secret scanning and SSH key handling
also belong there. `dev` may point at files but must not expose secrets, hash
or sign artifacts, or report security metadata, so those candidates are
deliberately excluded from this list.

## Structural exceptions and known debt

- No Rust source file currently exceeds the 100-line target; no size exception
  is recorded in [01 Architecture](01-architecture.md).
- There is no `platform/` folder in this layer: OS-specific behavior is owned by
  `dirrs`, `reviewers`, `xfetch-layer-api` or minimal `#[cfg]` helpers at the
  `util/` edge.
- Remaining bounded I/O guards (per-file read limits, captured subprocess
  output, binary/UTF-8 skips) are documented in feature contracts and do not
  reintroduce default count caps. Any future exception to the 100-line rule must
  be recorded in `01-architecture.md` and tracked here.
