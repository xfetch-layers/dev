# Candidates and boundaries

[Structure index](../structure.md) · [Español](../../es/structure/05-candidates-and-boundaries.md)

## Candidate developer utilities

Read-only, offline additions that fit the `dev` layer and do **not** overlap
the `security` layer. They keep the feature contract (`--help`, `--json` where
structured, bounded IO, no network, no secrets) and exit with code `2` on
validation errors.

| Candidate | Command | Why it fits |
| --- | --- | --- |
| Environment key diff | `xfetch dev project env` | Compare keys across `.env`, `.env.example` and `.env.sample`; report missing/extra keys, never values. |
| Script inventory | `xfetch dev project tasks` | List `package.json` scripts, Makefile targets, justfile/Taskfile tasks and Cargo aliases. |
| File hygiene | `xfetch dev review file-hygiene` | Trailing whitespace, CRLF, missing final newline, BOM and long lines. |
| Merge markers | `xfetch dev review conflicts` | Detect leftover `<<<<<<<` / `>>>>>>>` markers in tracked files. |
| Tool doctor | `xfetch dev tools doctor` | Compare toolchain pins and CI requirements against installed tools. |
| Release notes | `xfetch dev release notes` | Draft notes from conventional commits since the last tag. |
| Exposed ports | `xfetch dev project ports` | Read `EXPOSE` and Compose `ports` entries from container files. |
| CI explain | `xfetch dev ci explain` | Summarize workflow jobs, matrix and triggers from local files. |

## Boundary with the `security` layer

The `security` layer owns inventory collection, OpenSSH signing/verification,
report comparison and file metadata (permissions, owner, mode, inode, sizes,
timestamps). Hashing, manifest generation, secret scanning and SSH key handling
also belong there. `dev` may point at files but must not read secrets, hash or
sign artifacts, or report security metadata, so those candidates are
deliberately excluded from this list.
