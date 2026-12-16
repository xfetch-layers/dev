# Layer and release

[Structure index](../structure.md) · [Español](../../es/structure/03-layer-and-release.md)

## Layer manifest

`xfetch-layer.json` at the repository root:

```json
{
  "manifest_version": 1,
  "name": "dev",
  "version": "0.2.0",
  "description": "Developer workflow toolkit for xfetch",
  "kind": "layer",
  "runtime": "native",
  "entry": "run",
  "sdk_version": "0.3.3",
  "min_xfetch_version": "1.0.5",
  "limits": {
    "timeout_ms": 30000,
    "memory_mb": 64,
    "output_kb": 128,
    "host_call_kb": 64
  }
}
```

The directory name, manifest name, install name and binary name all use `dev`:

```text
xfetch-layer-dev
```

## Catalog entry

`index.json` contains exactly one entry:

```json
{
  "schema_version": 1,
  "catalog_version": "0.2.0",
  "entries": [
    {
      "name": "dev",
      "description": "Developer workflow toolkit for xfetch",
      "version": "0.2.0",
      "kind": "layer",
      "runtime": "native",
      "path": ".",
      "install": "dev",
      "sdk_version": "0.3.3",
      "min_xfetch_version": "1.0.5"
    }
  ]
}
```

`path` is `.` because the repository root is the layer source.

Generate it with:

```bash
python3 scripts/generate_catalog.py
python3 scripts/generate_catalog.py --check
```

## Release

1. Bump `version` in `Cargo.toml` and `xfetch-layer.json`.
2. Update `CHANGELOG.md`.
3. Regenerate `index.json`.
4. Run `bash scripts/ci.sh`.
5. Tag and publish from the category repository.
6. Verify Git cleanliness and the release tag with `xfetch git release <version>`.
7. Ensure the `dev` route in `xfetch-layers/catalog` points at this repository.

## Publishing the `reviewers` crate

`libs/reviewers` is independent from the layer release. It is pure `std` with
no external, IO or path dependencies, so it can be moved to its own repository
and published. The layer declares `reviewers = "0.1.0"` as if it were already
published and uses a temporary `[patch.crates-io]` in the root `Cargo.toml`
while the workspace copy exists:

1. Copy `libs/reviewers` to the new repository (keep `Cargo.toml`,
   `README.md` and `src/`).
2. Set the final `repository` and `homepage` fields in its `Cargo.toml`.
3. Run `cargo test` and `cargo package` inside the crate.
4. Publish with `cargo publish`.
5. In this repository, remove `libs/reviewers` from `[workspace].members`,
   delete the folder and remove the temporary `[patch.crates-io]` entry. The
   dependency is already `reviewers = "0.1.0"`, so no dependency edit is
   needed.

Until then the layer uses `reviewers = "0.1.0"` plus the local patch
`reviewers = { path = "libs/reviewers" }` under `[patch.crates-io]`.
