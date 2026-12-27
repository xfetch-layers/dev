# Structure

> X: **Feature-first modular monolith: one installable layer crate with features as vertical slices that own commands, parsing, IO and tests, using the external `reviewers` crate for pure document validators; module façades, explicit command dispatch, a thin protocol core, and each feature's documentation separated from code under `docs/<lang>/features/`.**

## Where everything lives

Four top-level territories separate code, documentation, automation and layer
metadata. Arrows explain what belongs at each level and what may live inside.

```text
dev/                                  -> repository root: one installable layer
├── Cargo.toml, Cargo.lock, xfetch-layer.json, index.json, README.md, CHANGELOG.md
│                                     -> crate, layer manifest, catalog entry, entry point and history
├── src/                              -> CODE ONLY: no Markdown files live here
│   ├── main.rs                       -> binary entry point; calls features::run()
│   └── features/                     -> one folder per feature (vertical slice)
│       ├── mod.rs, feature.rs, layer.rs, registry.rs -> thin protocol core and feature registry
│       ├── help.rs                   -> top-level progressive --help
│       ├── util/                     -> shared helpers by concern (args, fs, process, semver, toolchain)
│       └── <feature>/                -> mod.rs (Feature impl + dispatch) + help.rs (+ tests.rs when present)
│           └── <subcommand>/         -> mod.rs + help.rs (+ tests.rs when present) + support files (detect, render, validate, options)
│           ├── <group>/              -> optional group façade + group helpers + subcommand folders
│           └── <helper>.rs           -> feature-wide helpers (walk, format, versions)
├── docs/                             -> DOCUMENTATION ONLY: mirrors languages
│   ├── README.md                     -> documentation index
│   ├── en/                           -> guides 01–07, structure.md map/index, features/<feature>.md, structure/*.md
│   └── es/                           -> guides 01–07, estructura.md map/index, features/<feature>.md, structure/*.md
├── scripts/                          -> generate_catalog.py and ci.sh
└── .github/workflows/ci.yml          -> continuous integration
```

### Rules of place and subdivision

- **Domains never mix.** Code lives under `src/`, docs under `docs/`,
  automation under `scripts/` and `.github/`, metadata at the root. No `.md`
  file belongs under `src/`.
- **Document validators and pure helpers live in an external crate.**
  `reviewers` uses only `std`, with no IO or external dependencies, and does
  not depend on the layer (format validators, file hygiene, dotenv keys and
  other pure helpers), and has no filesystem access. Directory tree scanning,
  streaming visits and base rendering live in the external `dirrs` crate; the
  layer owns CLI parsing and text/JSON/JSONL rendering. Production and released
  builds use the crates.io
  releases `reviewers = "0.1.3"` and `dirrs = "0.1.2"`; local development may
  temporarily point at workspace checkouts whose paths depend on the workspace
  layout. Both crates live in their own repositories and are released
  independently.
- **One feature = one code folder + one doc file per language.** A feature
  `<feature>` lives in `src/features/<feature>/` and is documented in
  `docs/en/features/<feature>.md` and `docs/es/features/<feature>.md`.
  `mod.rs` is its façade; each subcommand gets a folder with `mod.rs` plus
  short support modules; feature-wide helpers stay at the feature root; helpers
  shared by several features live in `util/`. Tests stay beside their module.
- **Docs mirror by language and audience.** `docs/en/` and `docs/es/` each hold
  general guides, `structure.md`/`estructura.md` as essential map and index,
  `features/` with one full-morphology file per feature, and `structure/` with
  the detailed chapters linked below. `docs/README.md` indexes both languages.
- **Thin core, explicit growth.** `main.rs`, `layer.rs`, `registry.rs` and
  `feature.rs` stay thin. Adding a feature adds one slice, two feature docs,
  links and tests; adding a subcommand adds one folder and its section in both
  feature docs.

## Summary of the rest

This page is the essential map; remaining material is split into focused docs:

- **Model and architecture:** one installable layer crate with feature modules,
  using the external `reviewers` crate for document formats; feature-first
  layer-first modular monolith with façades, recursive responsibility splits,
  a 100-line file target and collect → model → render. Git state lives in the
  separate `git` layer.
- **Code and packaging:** full repository tree, module split examples, `review`
  walkthrough, layer manifest, catalog entry and release checklist.
- **Development and scope:** adding features/commands, contracts, validation,
  local install, `xfetch-layer-api` dependency model, candidate utilities and
  the boundary with `security`.

## Structure detail index

- [01 Architecture](structure/01-architecture.md) — constitution, target structure model, layer flow and conventions.
- [02 Code layout](structure/02-code-layout.md) — full tree, core files, split examples and `review`.
- [03 Layer and release](structure/03-layer-and-release.md) — manifest, catalog entry and release checklist.
- [04 Development](structure/04-development.md) — adding features, contracts, validation, install and dependencies.
- [05 Candidates and boundaries](structure/05-candidates-and-boundaries.md) — candidate utilities and `security` boundary.
