# Changelog

## Unreleased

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
