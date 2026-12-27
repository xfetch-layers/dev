# Dev release

The `dev` layer is a native layer distributed from
`github.com/xfetch-layers/dev`. Catalog installs prefer the published prebuilt
artifacts listed in `xfetch-artifacts.json` and fall back to a source build
when no artifact is available or `--source` is used.

## Version sources

The version must agree in:

- `Cargo.toml` (`package.version`)
- `xfetch-layer.json` (`version`)
- `index.json` (`catalog_version` and `entries[0].version`)
- `CHANGELOG.md` (the release section)

The catalog version is generated from the manifest by
`scripts/generate_catalog.py`. The current release line is **0.1.0**.

## Release checklist

1. Bump `version` in `Cargo.toml` and `xfetch-layer.json`.
2. Update `CHANGELOG.md` with the release date and changes.
3. Regenerate the catalog:

   ```bash
   python3 scripts/generate_catalog.py
   ```

4. Run the full local checks:

   ```bash
   bash scripts/ci.sh
   ```

5. Verify the version and manifest preflight:

   ```bash
   xfetch dev release check
   xfetch dev release semver
   ```

6. Commit the version, changelog and index changes.
7. Push or merge the release commit to `main`. The `Native artifacts` workflow
   builds the layer for every supported target, publishes the raw binaries as
   assets of the `vX.Y.Z` GitHub Release and commits the resulting URLs and
   SHA-256 digests to `xfetch-artifacts.json` on `main`. Published assets are
   immutable; bump the version to publish new binaries.
8. Verify the Git-side release checks in the `git` layer:

   ```bash
   xfetch git release 0.1.0
   ```

9. Confirm that the `dev` route in `xfetch-layers/catalog` points at this
   repository and that its `index` URL is current.

## Versioning rules

- Use semantic versions: `major.minor.patch` with optional pre-release/build
  suffixes.
- A new feature or command bumps the minor version; fixes bump the patch.
- Keep `sdk_version` (`0.3.3`) and `min_xfetch_version` (`1.0.5`) accurate in
  both the manifest and the catalog entry.
- Do not create a new catalog entry for a feature. Release the same `dev` layer
  with a new version.

## Distribution notes

- The layer is installed native and runs unsandboxed; users install it from the
  catalog with `xfetch layer install dev`.
- The catalog install downloads the prebuilt binary for the host target from
  the GitHub Release referenced by `xfetch-artifacts.json`. Use
  `xfetch layer install dev --source` (or `xfetch layer update dev --source`)
  to compile from the committed repository content. Local working-tree changes
  are only used by `xfetch layer install .`.
- `xfetch-artifacts.json` is the sidecar consumed by the core (`schema_version`
  1, `kind: "layer"`, one URL and SHA-256 per target). It is updated by
  automation on `main`; do not edit it by hand unless repairing a release.
- CI validates the crate, catalog index and artifact sidecar. On pushes and
  merges to `main` only, the `Native artifacts` workflow builds and publishes
  the prebuilt binaries, updates the sidecar and verifies every published
  asset. It does not publish the catalog.
- `xfetch dev release check` verifies version files and `CHANGELOG.md`;
  version mismatches and missing manifests fail the check. Git cleanliness and
  release tags are checked by the `git` layer with `xfetch git release <version>`.

## The `reviewers` crate

Document format validators and pure text helpers (links, imports, semver,
hygiene, dotenv keys and others) live in the external `reviewers`
crate, published independently at
[rscluster/reviewers](https://github.com/rscluster/reviewers) and on crates.io.
Its version is independent from the layer version. Production and released
builds use `reviewers = "0.1.3"` from crates.io; local development may
temporarily patch it to a workspace checkout whose path depends on the
workspace layout. Update the dependency when a newer crate release is needed.

Directory tree scanning, streaming visits, tree models and base text rendering
live in the sibling `dirrs` library
([rscluster/dirrs](https://github.com/rscluster/dirrs)), also published
independently on crates.io. The layer owns CLI parsing and text/JSON/JSONL
rendering; `reviewers` remains a pure in-memory library with no filesystem
access. Production and released builds use `dirrs = "0.1.1"` from crates.io;
local development may temporarily patch it to a workspace checkout. Update its
version when a newer release is published.

## Related documents

- [Development](04-development.md)
- [Testing](05-testing.md)
- [Troubleshooting](07-troubleshooting.md)
- [Layer structure](structure.md)
