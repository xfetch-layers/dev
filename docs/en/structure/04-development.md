# Development

[Structure index](../structure.md) · [Español](../../es/structure/04-development.md)

## Adding a feature

1. Create `src/features/<name>/mod.rs` with its `Feature` implementation and
   `static FEATURE` plus a feature `help.rs` and, when it has tests, a sibling
   `tests.rs`. If the feature has subcommands, create one folder per subcommand
   named after it (`<subcommand>/mod.rs`) with its own `help.rs` and optional
   `tests.rs`.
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

- accept `-h`/`--help` at feature and command level with progressive help
  (feature list → feature commands → command options) rendered from each level's
  `help.rs`;
- support `--json` when it produces structured data;
- print human-readable text by default;
- keep stdout for the result and stderr for diagnostics;
- return a non-zero exit code for invalid input when it is a validator;
- bound file reads and subprocess output;
- avoid network access unless explicitly required;
- not print secrets (including values from `.env` files).

## Validation

```bash
bash scripts/ci.sh
```

It runs:

```bash
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
python3 scripts/generate_catalog.py --check
python3 -m json.tool index.json
```

## Local install

```bash
cargo build
xfetch layer install .
xfetch dev summary
```

The direct path uses the working tree. A catalog install by name uses
`XFETCH_LAYER_REPO` and only sees committed repository content.

## Dependency model

`Cargo.toml` declares the published version:

```toml
[dependencies]
xfetch-layer-api = "0.3.3"
```

The published dependencies (`xfetch-layer-api = "0.3.3"`,
`reviewers = "0.1.2"` and `dirrs = "0.1.0"`) are resolved from crates.io in
regular builds and CI; CI does not apply local patches. During local multi-repo
development, an optional gitignored `.cargo/config.toml` can point Cargo at
local checkouts when testing unpublished changes:

```toml
[patch.crates-io]
xfetch-layer-api = { path = "../../api/crates/layer-api" }
reviewers = { path = "../../../rscluster/reviewers" }
dirrs = { path = "../../../rscluster/dirrs" }
```

Keep that file local and gitignored; remove it or revert to registry
resolution before publishing or pushing.

Document format validators come from the external `reviewers` crate, declared
as a version-only dependency:

```toml
[dependencies]
reviewers = "0.1.2"
```

The crate has its own repository and release cycle. Update the dependency
version when a newer release is needed.
