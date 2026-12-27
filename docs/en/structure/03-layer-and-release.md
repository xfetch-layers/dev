# Layer and release

[Structure index](../structure.md) · [Español](../../es/structure/03-layer-and-release.md)

## Layer manifest

`xfetch-layer.json` at the repository root:

```json
{
  "manifest_version": 1,
  "name": "dev",
  "version": "0.1.1",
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
  "catalog_version": "0.1.1",
  "entries": [
    {
      "name": "dev",
      "description": "Developer workflow toolkit for xfetch",
      "version": "0.1.1",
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

## The `reviewers` dependency

Document format validators and pure text helpers (links, imports, semver,
hygiene, dotenv keys and others) live in the external
[`reviewers`](https://github.com/rscluster/reviewers) crate, published on
crates.io with its own versioning and release cycle. Production and released
builds use `reviewers = "0.1.3"` from crates.io; local multi-repo development
may temporarily patch it to a workspace checkout, with a path that depends on
your workspace layout. The layer does not vendor or publish the crate.

Directory tree scanning, streaming visits and base rendering live in the
sibling [`dirrs`](https://github.com/rscluster/dirrs) crate, published on
crates.io with its own release cycle. Production and released builds use
`dirrs = "0.1.2"` from crates.io; local development may temporarily patch it to
a workspace checkout. The layer owns CLI parsing and text/JSON/JSONL rendering,
and does not vendor or publish `dirrs` either. `reviewers` remains a pure
in-memory library with no filesystem access.
