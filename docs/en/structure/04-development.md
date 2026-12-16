# Development

[Structure index](../structure.md) · [Español](../../es/structure/04-development.md)

## Adding a feature

1. Create `src/features/<name>/mod.rs` with its `Feature` implementation and
   `static FEATURE`. If the feature has subcommands, create one folder per
   subcommand named after it (`<subcommand>/mod.rs`).
2. Add `<name>` to `declare_features!` in `src/features/mod.rs`.
3. Add its feature reference in `docs/en/features/<name>.md` and
   `docs/es/features/<name>.md` with the full command morphology, and link it
   from `README.md`, `docs/README.md` and the structure guides.
4. Add tests.
5. Run `bash scripts/ci.sh`.

Do not edit `src/main.rs`, `src/features/layer.rs` or
`src/features/registry.rs` for a normal command feature. Do not add a new
catalog entry and do not split the feature into another repository unless it
stops being a developer feature.

## Feature contracts

Every feature should:

- accept `--help`;
- support `--json` when it produces structured data;
- print human-readable text by default;
- keep stdout for the result and stderr for diagnostics;
- return a non-zero exit code for invalid input when it is a validator;
- bound file reads and subprocess output;
- avoid network access unless explicitly required;
- not read secrets.

## Validation

```bash
bash scripts/ci.sh
```

It runs:

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
python3 scripts/generate_catalog.py --check
python3 -m json.tool index.json
```

## Local install

```bash
cargo build
xfetch layer install .
xfetch git --short
```

The direct path uses the working tree. A catalog install by name uses
`XFETCH_LAYER_REPO` and only sees committed repository content.

## Dependency model

`Cargo.toml` declares the published version:

```toml
[dependencies]
xfetch-layer-api = "0.3.3"
```

Local development uses a gitignored `.cargo/config.toml`:

```toml
[patch.crates-io]
xfetch-layer-api = { path = "../../api/crates/layer-api" }
```

CI generates the same patch from a sibling API clone. When
`xfetch-layer-api` 0.3.3 is published, the patch is no longer required.

The workspace has a second member, `libs/reviewers`, a pure `std` crate with
no external or IO dependencies. The layer declares it as if it were already
published, and a temporary root patch resolves the local workspace copy:

```toml
[workspace]
members = [".", "libs/reviewers"]

[dependencies]
reviewers = "0.1.0"

[patch.crates-io]
reviewers = { path = "libs/reviewers" }
```

Because the dependency is already version-only, publishing to crates.io only
requires removing the `[patch.crates-io]` entry and the workspace member when
the crate moves to its own repository.
