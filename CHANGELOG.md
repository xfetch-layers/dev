# Changelog

## 11-12-2026

### Changed

- Moved the git feature out of `dev` into the standalone `git` layer published
  from `xfetch-layers/github`. `xfetch dev git ...` is now `xfetch git ...`.
- `xfetch dev summary` no longer includes git state. Use `xfetch git --short`
  for repository context and `xfetch dev summary` for project and tools.

## 10-12-2026

### Added

- `xfetch dev git` now covers `status`, `branch`, `tags`, `since`, `stash`,
  `changelog`, `commit`, `hooks`, `tracked-ignored`, `large` and `binary`.
- `xfetch dev project` now covers `detect`, `doctor`, `readme`, `license`,
  `editorconfig`, `structure`, `gitignore`, `todo`, `size`, `container`,
  `workspace`, `deps` and `ci`.
- `xfetch dev tools` now covers `versions`, `env` and `toolchain`.
- `xfetch dev review` now covers `doc`, `links`, `shell`, `changelog`, `toc`
  and `schema`.
- New `xfetch dev release` feature with `check` and `semver`.
- New `xfetch dev summary` feature for a one-shot project, git and tool
  overview.
- New `xfetch dev check` feature to detect and run project formatters, linters
  and tests.
- `src/features/util.rs` with bounded command/file helpers, path resolution and
  toolchain pin detection.
- JSON output for every new command.
- Per-feature README files for the new commands.

### Changed

- Bumped the layer to `0.2.0` in `Cargo.toml`, `xfetch-layer.json` and
  `index.json`.
- Moved semver validation into the shared utility module.

## 08-12-2026

### Changed

- Reworked the layer internals around a feature registry. `src/main.rs` now
  only calls `features::run()`; `src/features/layer.rs` owns protocol
  handling, dispatch, help and `describe`; each feature implements the shared
  `Feature` trait. Adding a feature now requires a new folder plus one entry
  in `declare_features!` in `src/features/mod.rs`. The XFetch Layers API is
  unchanged.
- Slimmed the root README and moved detailed structure and usage guidance to
  `docs/` and per-feature README files.

## 07-12-2026

### Added

- Single `dev` layer installed as `xfetch-layer-dev`; features are installed
  and versioned together.
- `xfetch dev git`: repo, branch, commit, status and upstream context.
- `xfetch dev project`: markers, languages and package managers.
- `xfetch dev tools`: installed tool versions.
- `xfetch dev review doc`: JSON, JSONC, TOML and Markdown validation with
  `--format auto|json|jsonc|toml|markdown` and JSON reports.
- Feature folders under `src/features/`; format parsers under
  `src/features/review/parser/` (`json`, `jsonc`, `toml`, `markdown`).
- Generated `index.json` catalog with one `dev` entry.
- English and Spanish structure documentation.
- Local validation with `scripts/ci.sh`.
- GitHub Actions workflow for the category repository.

### Security

- Bumped `serde_json` to `1.0.157` to address RUSTSEC-2026-0649 and
  RUSTSEC-2026-0650.
- `cargo audit --deny warnings` is clean.

### Maintenance

- `Cargo.toml` targets `xfetch-layer-api = "0.3.3"`; local and CI builds patch
  crates.io to a sibling API checkout until the crate is published.
- Committed `Cargo.lock` for reproducible builds.
