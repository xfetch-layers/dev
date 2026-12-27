# Development

[Structure index](../structure.md) · [Español](../../es/structure/04-development.md)

## Before you start

Read [01 Architecture](01-architecture.md) and follow its
[Target Structure Model](01-architecture.md#target-structure-model). Before
editing, decide the owning feature and the exact responsibility of the change:

- Keep each `.rs` file at 100 lines or fewer (`wc -l`, including tests). If a
  file crosses 100 lines or mixes workflows, replace it with a same-named
  folder (`foo.rs` -> `foo/mod.rs` plus focused child files) and repeat
  recursively if a child grows again. Do not create speculative empty folders
  or catch-all `utils` files.
- Keep `mod.rs` as a facade: submodule declarations and narrow re-exports only;
  business logic lives in named child modules.
- Default to private visibility. Use `pub(super)` for parent/sibling helpers and
  `pub(crate)` only for curated internal seams shared across modules/features.
  Do not import another feature's private submodules.
- Delegate reusable pure text logic to `reviewers`, tree scanning/base
  rendering to `dirrs`, and layer protocol to `xfetch-layer-api`; do not add
  filesystem IO to `reviewers` or duplicate pure validators in features.
- Keep collection, model and rendering separate. Limits and traversal caps are
  explicit opt-in flags; do not add hidden count caps.
- Put tests beside the changed module (`tests.rs` or `tests/`) and keep layer
  protocol/help contract tests under `src/features/layer/tests/`.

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

Production and released builds resolve all dependencies from crates.io:

```toml
[dependencies]
xfetch-layer-api = "0.3.3"
reviewers = "0.1.3"
dirrs = "0.1.2"
```

During local multi-repo development, an optional gitignored
`.cargo/config.toml` can temporarily point Cargo at local workspace checkouts.
The paths below are examples and depend on your workspace layout:

```toml
[patch.crates-io]
xfetch-layer-api = { path = "../path/to/xfetch-cli/api/crates/layer-api" }
reviewers = { path = "../path/to/reviewers" }
dirrs = { path = "../path/to/dirrs" }
```

Keep that file local and gitignored; do not commit local path overrides.
Production, CI and catalog releases must use the crates.io versions above.

Document format validators come from the external `reviewers` crate, declared
as `reviewers = "0.1.3"` from crates.io for production; local development may
temporarily patch it to a workspace checkout. The crate has its own repository
and release cycle. Update the dependency version when a newer release is
needed.
